from itertools import product
import unittest

from examples.exposure import Exposure, fit


class ExposureTests(unittest.TestCase):
    def test_hand_fixture_and_rejection(self):
        trace = [(2, "fail"), (3, "fail"), (5, "repair"), (7, "repair"), (9, "fail")]
        x = fit(3, 0, 10, trace)
        self.assertEqual(x, Exposure(3, 2, 22, 6))
        self.assertEqual(x.rates(), (3/22, 1/3))
        self.assertEqual(fit(1, 0, 10, []).rates(), (0.0, None))
        for start, events in [
            (0, [(5, "fail")]), (0, [(1, "repair")]),
            (1, [(1, "fail")]), (0, [(3, "fail"), (2, "repair")]),
        ]:
            with self.assertRaises(ValueError):
                fit(1, start, 5, events)

    def test_against_per_tick_reference(self):
        valid = 0
        for population in range(1, 4):
            for start in range(population + 1):
                for actions in product((0, 1, -1), repeat=6):
                    events, down, up, busy = [], start, 0, 0
                    for time, action in enumerate(actions):
                        down += action
                        if not 0 <= down <= population:
                            break
                        if action:
                            events.append((time, "fail" if action > 0 else "repair"))
                        up += population - down
                        busy += down > 0
                    else:
                        x = fit(population, start, 6, events)
                        self.assertEqual((x.up_component_time, x.busy_repair_time), (up, busy))
                        valid += 1
        self.assertEqual(valid, 1925)
