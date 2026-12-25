"""Regression tests for long-thread seeding. Run with python3 scripts/perf_compare_test.py."""
import unittest
from unittest.mock import MagicMock

from perf_compare import perf_scenario, run_turns


class LongThreadTest(unittest.TestCase):
    def test_large_replies_match_stream_and_command_output(self):
        pad = 1024 * 1024
        steps = perf_scenario(1, pad)["variants"][0]["steps"]
        events = [step["send"] for step in steps if "send" in step]
        items = [e["params"]["item"] for e in events if e.get("method") == "item/completed"]
        reply, = [item for item in items if item.get("phase") == "final_answer"]
        command, = [item for item in items if item["type"] == "commandExecution"]
        self.assertEqual(len(command["aggregatedOutput"]), pad)
        self.assertEqual(len(reply["text"]), pad)
        streamed = "".join(e["params"]["delta"] for e in events
                           if e.get("method") == "item/agentMessage/delta" and e["params"]["itemId"] == reply["id"])
        self.assertEqual(streamed, reply["text"])
        turn, = [e["params"]["turn"] for e in events if e.get("method") == "turn/completed"]
        self.assertIn(reply, turn["items"])

    def test_dispatch_error_reported_before_waiting_for_run(self):
        server = MagicMock()
        client = server.connect.return_value.__enter__.return_value
        client.send.side_effect = ["1", "2"]
        client.frame.side_effect = [
            {"_tag": "Chunk", "requestId": "1", "values": [{"kind": "synchronized"}]},
            {"_tag": "Exit", "requestId": "2", "exit": {"_tag": "Failure", "cause": "Message exceeds limit"}},
            TimeoutError("no run started"),
        ]
        with self.assertRaisesRegex(RuntimeError, "message.dispatch failed.*Message exceeds limit"):
            run_turns(server, "thread:test", 1)
        self.assertLessEqual(len(client.send.call_args.args[1]["text"]), 120_000)


if __name__ == "__main__":
    unittest.main()
