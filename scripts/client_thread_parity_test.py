"""Guard the timing-dependent event orders in the Claude fixtures."""
import unittest

from client_thread_parity import missing_claude_race, steer_cancellation_race


class SteerCancellationTest(unittest.TestCase):
    def test_only_the_observed_pair_can_move(self):
        start = ["event turn-item.updated run_interrupt_request", "event provider-turn.updated"]
        message = "event turn-item.updated user_message"
        session = "event provider-session.updated"
        end = ["event provider-turn.updated", "event provider-thread.updated"]
        reference = start + [message, session] + end
        rust = start + [session, message] + end
        self.assertTrue(steer_cancellation_race(reference, rust))
        self.assertFalse(steer_cancellation_race(rust, reference))
        self.assertFalse(steer_cancellation_race(reference[1:], rust[1:]))
        self.assertFalse(steer_cancellation_race(reference, rust[:-1]))
        self.assertFalse(steer_cancellation_race(reference, start + [session] + end))
        self.assertFalse(steer_cancellation_race(reference, rust + [message]))
        self.assertFalse(steer_cancellation_race(reference, start + [session, message] + end[::-1]))


class MissingClaudeTest(unittest.TestCase):
    def test_only_the_last_ready_update_can_move_across_failure(self):
        def live(events):
            return {"items": [{"kind": "event", "dispatched": True,
                               "event": {"type": name, "payload": {"status": status, "type": kind}}}
                              for name, status, kind in events]}

        ready = ("provider-session.updated", "ready", None)
        failure = [("run-attempt.updated", "failed", None), ("turn-item.updated", "failed", "error"),
                   ("run.updated", "failed", None), ("node.updated", "failed", None),
                   ("provider-thread.updated", "idle", None)]
        end = [("checkpoint.captured", "ready", None)]
        reference = live([ready] * 3 + failure + end)
        rust = [ready] * 2 + failure + [ready] + end
        self.assertTrue(missing_claude_race(reference, live(rust)))
        self.assertFalse(missing_claude_race(live(rust), reference))
        self.assertFalse(missing_claude_race(reference, live(rust[1:])))
        self.assertFalse(missing_claude_race(reference, live(rust[:-2] + end)))
        self.assertFalse(missing_claude_race(reference, live(rust[:-2] + end + [ready])))
        self.assertFalse(missing_claude_race(reference, live(rust[:-2] + [("provider-session.updated", "failed", None)] + end)))


if __name__ == "__main__":
    unittest.main()
