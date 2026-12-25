"""Guard the one timing-dependent event swap in the Claude interrupt fixture."""
import unittest

from client_thread_parity import steer_cancellation_race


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


if __name__ == "__main__":
    unittest.main()
