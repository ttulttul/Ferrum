//! Issue targets are resolved against the project's own tracker bindings.
//! A standalone Linear URL must also belong to the authenticated workspace.
use super::{forge::*, *};

fn issue_error(e: Value) -> Refusal {
    let unavailable = match e["reason"].as_str() {
        Some("tool-missing") => "The tool this tracker is read through is not installed or set up.",
        Some("unauthenticated") => "This tracker has no working credentials.",
        _ => "Issues cannot be browsed for this project yet.",
    };
    if e["_tag"] == "IssueOperationError" {
        message(format!(
            "Issue operation {} failed: {}",
            e["operation"].as_str().unwrap_or(""),
            e["detail"].as_str().unwrap_or("")
        ))
    } else {
        message(unavailable)
    }
}

async fn rpc<S: McpHost>(host: &Arc<S>, method: &str, params: Value) -> Outcome {
    host.provider_dispatch(method.to_owned(), params)
        .await
        .ok_or_else(|| issue_error(Value::Null))?
        .map_err(issue_error)
}

fn project_scope(scopes: &Value, id: Option<&str>) -> Outcome {
    let id = id.ok_or_else(|| {
        message("Pass projectId: this MCP client is not running inside a T3 thread.")
    })?;
    rows(scopes)
        .iter()
        .find(|s| s["projectId"] == id)
        .cloned()
        .ok_or_else(|| {
            message(format!(
                "Project {id} was not found or has no issue tracker."
            ))
        })
}

/// Parsed Jira Cloud issue URL: `https://<site>.atlassian.net/browse/<PROJECT>-<n>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct JiraIssueLink {
    pub host: &'static str,
    pub workspace: String,
    pub scope: String,
    pub key: String,
}

pub(crate) fn parse_jira_issue_url(url: &url::Url) -> Option<JiraIssueLink> {
    static KEY: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"^([A-Z][A-Z0-9_]*)-[1-9][0-9]*$").unwrap());
    if url.scheme() != "https" || url.port().is_some() {
        return None;
    }
    let host = url.host_str()?;
    let suffix = ".atlassian.net";
    if host.len() <= suffix.len()
        || !host
            .get(host.len() - suffix.len()..)
            .is_some_and(|tail| tail.eq_ignore_ascii_case(suffix))
    {
        return None;
    }
    let path: Vec<_> = url.path_segments()?.collect();
    if path.len() < 2 || path[0] != "browse" {
        return None;
    }
    let key = path[1];
    let scope = KEY.captures(key)?[1].to_owned();
    Some(JiraIssueLink {
        host: "atlassian.net",
        workspace: host.to_ascii_lowercase(),
        scope,
        key: key.to_owned(),
    })
}

struct IssueUrl<'a> {
    tracker: &'static str,
    host: &'static str,
    scope: String,
    key: &'a str,
    workspace: Option<String>,
}

fn parse_issue(url: &url::Url) -> Option<IssueUrl<'_>> {
    static KEY: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"^([A-Z][A-Z0-9_]*)-[1-9][0-9]*$").unwrap());
    if let Some(jira) = parse_jira_issue_url(url) {
        let key = url.path_segments()?.nth(1)?;
        return Some(IssueUrl {
            tracker: "jira",
            host: jira.host,
            scope: jira.scope,
            key,
            workspace: Some(jira.workspace),
        });
    }
    let path: Vec<_> = url.path_segments()?.collect();
    match (url.scheme(), url.host_str()?, path.as_slice()) {
        ("https", "linear.app", [workspace, "issue", key, ..])
            if url.port().is_none() && !workspace.is_empty() =>
        {
            let captures = KEY.captures(key)?;
            Some(IssueUrl {
                tracker: "linear",
                host: "linear.app",
                scope: captures[1].to_owned(),
                key,
                workspace: Some((*workspace).to_owned()),
            })
        }
        ("https" | "http", "github.com", [owner, repo, "issues", key, ..])
            if !owner.is_empty()
                && !repo.is_empty()
                && key.bytes().all(|c| c.is_ascii_digit())
                && key.parse::<u64>().ok()? > 0 =>
        {
            Some(IssueUrl {
                tracker: "github",
                host: "github.com",
                scope: format!("{owner}/{repo}"),
                key,
                workspace: None,
            })
        }
        _ => None,
    }
}

struct Target {
    identity: Value,
    detail: Option<Value>,
}

async fn resolve<S: McpHost>(
    host: &Arc<S>,
    scopes: &Value,
    project: Option<&str>,
    args: &Value,
) -> Result<Target, Refusal> {
    let Some(raw) = args["url"].as_str() else {
        let key = args["key"].as_str().ok_or_else(|| {
            message("Pass either url, or key (with projectId when not running inside a T3 thread).")
        })?;
        let mut identity = project_scope(scopes, project)?;
        identity["key"] = json!(key);
        return Ok(Target {
            identity,
            detail: None,
        });
    };
    let invalid =
        || message("Issue operation resolveUrl failed: This is not a recognised issue URL.");
    let url = url::Url::parse(raw).map_err(|_| invalid())?;
    let parsed = parse_issue(&url).ok_or_else(invalid)?;
    let authority = &url[url::Position::BeforeHost..url::Position::AfterPort];
    let mut identity = rows(scopes)
        .iter()
        .filter(|s| {
            s["tracker"] == parsed.tracker
                && (s["host"].as_str() == Some(parsed.host)
                    || s["host"].as_str() == Some(authority))
        })
        .min_by_key(|s| {
            (
                !s["scope"]
                    .as_str()
                    .unwrap_or("")
                    .eq_ignore_ascii_case(&parsed.scope),
                s["projectId"].as_str() != project,
            )
        })
        .cloned()
        .or_else(|| {
            (parsed.tracker == "jira").then(|| {
                project.map(|pid| {
                    json!({
                        "projectId": pid,
                        "tracker": "jira",
                        "host": parsed.host,
                        "scope": parsed.scope,
                    })
                })
            })?
        })
        .ok_or_else(|| issue_error(Value::Null))?;
    if !identity["scope"]
        .as_str()
        .unwrap_or("")
        .eq_ignore_ascii_case(&parsed.scope)
    {
        identity["scope"] = json!(parsed.scope);
    }
    identity["key"] = json!(parsed.key);
    identity["url"] = json!(raw);
    let detail = if let Some(workspace) = parsed.workspace {
        let detail = rpc(host, "issues.detail", identity.clone()).await?;
        let canonical = detail["url"].as_str().and_then(|u| url::Url::parse(u).ok());
        if canonical
            .as_ref()
            .and_then(parse_issue)
            .and_then(|p| p.workspace)
            != Some(workspace)
        {
            return Err(message("Issue operation resolveUrl failed: This issue URL does not belong to the connected workspace."));
        }
        Some(detail)
    } else {
        None
    };
    Ok(Target { identity, detail })
}

fn summary(row: &Value) -> Value {
    let mut result = fields(
        row,
        &[
            "projectId",
            "tracker",
            "host",
            "scope",
            "key",
            "url",
            "displayKey",
            "title",
            "state",
        ],
    );
    result["author"] = row["author"]["login"].clone();
    for (field, key) in [("assignees", "login"), ("labels", "name")] {
        result[field] = json!(rows(&row[field])
            .iter()
            .map(|v| &v[key])
            .collect::<Vec<_>>());
    }
    result
}

fn read_result(target: &Value, detail: &Value) -> Value {
    let mut result = summary(detail);
    for (key, value) in target.as_object().into_iter().flatten() {
        result[key] = value.clone();
    }
    for key in [
        "writable",
        "capabilities",
        "states",
        "createdAt",
        "updatedAt",
        "closedAt",
        "body",
    ] {
        result[key] = detail[key].clone();
    }
    result["comments"]=json!(rows(&detail["comments"]).iter().map(|c|json!({"id":c["id"],"author":c["author"]["login"],"body":c["body"],"createdAt":c["createdAt"]})).collect::<Vec<_>>());
    result["commentsTruncated"] = json!(!detail["commentsCursor"].is_null());
    result["linkedPullRequests"] = json!(rows(&detail["linkedPullRequests"])
        .iter()
        .map(|pr| fields(pr, &["url", "title", "state", "closesIssue"]))
        .collect::<Vec<_>>());
    result
}

pub(super) async fn call<S: McpHost>(
    host: &Arc<S>,
    caller: &Caller,
    name: &str,
    args: &Value,
) -> Outcome {
    if matches!(
        name,
        "create_issue" | "comment_on_issue" | "set_issue_state"
    ) {
        writer(&**host, caller).await?;
    }
    let thread = if matches!(name, "link_issue" | "unlink_issue" | "list_thread_issues") {
        thread(&**host, caller, args, name != "list_thread_issues", true).await?
    } else {
        Value::Null
    };
    if name == "list_thread_issues" {
        return Ok(
            json!({"issues":rows(&thread["issues"]).iter().map(|item|fields(item,&["projectId","tracker","host","scope","key","url","source","displayKey","title"])).collect::<Vec<_>>()}),
        );
    }
    require_issues(caller)?;
    let project = args["projectId"]
        .as_str()
        .or(thread["projectId"].as_str())
        .or_else(|| caller.thread.as_ref().map(|t| t.project_id.as_str()));
    let scopes = rpc(host, "issues.projectScopes", json!({})).await?;
    if name == "list_issues" {
        let scope = project_scope(&scopes, project)?;
        let mut params = fields(args, &["query", "limit", "cursors"]);
        params["projectId"] = scope["projectId"].clone();
        params["state"] = json!(args["state"].as_str().unwrap_or("open"));
        let result = rpc(host, "issues.list", params).await?;
        let issues = rows(&result["entries"])
            .iter()
            .map(|entry| {
                let mut out = summary(entry);
                out["updatedAt"] = entry["updatedAt"].clone();
                out["commentCount"] = entry["commentCount"].clone();
                out
            })
            .collect::<Vec<_>>();
        return Ok(
            json!({"issues":issues,"nextCursors":result["nextCursors"],"errors":rows(&result["errors"]).iter().map(|e|fields(e,&["projectId","message"])).collect::<Vec<_>>()}),
        );
    }
    if name == "create_issue" {
        let mut scope = project_scope(&scopes, project)?;
        let mut params = scope.clone();
        params["title"] = args["title"].clone();
        params["body"] = json!(args["body"].as_str().unwrap_or(""));
        for field in ["labels", "assignees"] {
            params[field] = json!(rows(&args[field]));
        }
        let result = rpc(host, "issues.create", params).await?;
        for key in ["key", "url", "displayKey"] {
            scope[key] = result[key].clone();
        }
        return Ok(scope);
    }
    let Target {
        mut identity,
        detail,
    } = resolve(host, &scopes, project, args).await?;
    if matches!(name, "comment_on_issue" | "set_issue_state") {
        let mut params = identity.clone();
        let (op, key) = if name == "comment_on_issue" {
            ("issues.comment", "body")
        } else {
            ("issues.setState", "state")
        };
        params[key] = args[key].clone();
        if name == "comment_on_issue" {
            if let Some(audience) = args.get("audience").filter(|v| !v.is_null()) {
                params["audience"] = audience.clone();
            }
        }
        rpc(host, op, params).await?;
        return Ok(identity);
    }
    let existing = rows(&thread["issues"])
        .iter()
        .find(|link| crate::thread_projection::same_link(link, &identity, true));
    if name == "unlink_issue" {
        if let Some(link) = existing {
            dispatch(
                host,
                &thread,
                "thread.issue.unlink",
                "mcp-issue-unlink",
                fields(&identity, &["tracker", "host", "scope", "key"]),
                "Could not change the issue link.",
            )
            .await?;
            identity["url"] = link["url"].clone();
        }
        identity["wasLinked"] = json!(existing.is_some());
        return Ok(identity);
    }
    let detail = match detail {
        Some(detail) => detail,
        None => rpc(host, "issues.detail", identity.clone()).await?,
    };
    if name == "read_issue" {
        return Ok(read_result(&identity, &detail));
    }
    if identity["url"].is_null() {
        identity["url"] = detail["url"].clone();
    }
    if existing.is_none() {
        let mut params = identity.clone();
        params["displayKey"] = detail["displayKey"].clone();
        params["title"] = detail["title"].clone();
        params["source"] = json!("agent");
        dispatch(
            host,
            &thread,
            "thread.issue.link",
            "mcp-issue-link",
            params,
            "Could not change the issue link.",
        )
        .await?;
    }
    identity["alreadyLinked"] = json!(existing.is_some());
    Ok(identity)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_jira_linear_and_github_issue_urls() {
        let jira = url::Url::parse("https://Acme.Atlassian.net/browse/ENG-123").unwrap();
        let parsed = parse_issue(&jira).expect("jira url");
        assert_eq!(parsed.tracker, "jira");
        assert_eq!(parsed.host, "atlassian.net");
        assert_eq!(parsed.scope, "ENG");
        assert_eq!(parsed.key, "ENG-123");
        assert_eq!(parsed.workspace.as_deref(), Some("acme.atlassian.net"));

        assert!(
            parse_issue(&url::Url::parse("http://acme.atlassian.net/browse/ENG-1").unwrap())
                .is_none()
        );
        assert!(
            parse_issue(&url::Url::parse("https://atlassian.net/browse/ENG-1").unwrap()).is_none()
        );
        assert!(
            parse_issue(&url::Url::parse("https://acme.atlassian.net/browse/ENG-0").unwrap())
                .is_none()
        );

        let linear = url::Url::parse("https://linear.app/acme/issue/ENG-42/title").unwrap();
        let parsed = parse_issue(&linear).expect("linear url");
        assert_eq!(parsed.tracker, "linear");
        assert_eq!(parsed.host, "linear.app");
        assert_eq!(parsed.scope, "ENG");
        assert_eq!(parsed.key, "ENG-42");
        assert_eq!(parsed.workspace.as_deref(), Some("acme"));

        let gh = url::Url::parse("https://github.com/acme/web/issues/9").unwrap();
        let parsed = parse_issue(&gh).expect("github url");
        assert_eq!(parsed.tracker, "github");
        assert_eq!(parsed.host, "github.com");
        assert_eq!(parsed.scope, "acme/web");
        assert_eq!(parsed.key, "9");
        assert_eq!(parsed.workspace, None);
    }
}
