"""Fit per-component failure and busy-server repair rates from a finite-pool trace.

The observation window is [0, horizon), with an observed initial down count.
Constant exponential hazards, identical components, one work-conserving repairer,
and a fixed observation horizon are assumed. No confidence intervals are implied.
"""
from dataclasses import dataclass


@dataclass(frozen=True)
class Exposure:
    failures: int
    repairs: int
    up_component_time: int
    busy_repair_time: int

    def rates(self):
        return (
            self.failures / self.up_component_time if self.up_component_time else None,
            self.repairs / self.busy_repair_time if self.busy_repair_time else None,
        )


def fit(population: int, initial_down: int, horizon: int,
        events: list[tuple[int, str]]) -> Exposure:
    """Integrate risk-set size and busy status between observed events."""
    u64_max = (1 << 64) - 1
    if (not all(type(x) is int for x in (population, initial_down, horizon))
            or not 0 < population <= u64_max
            or not 0 <= initial_down <= population
            or not 0 < horizon <= u64_max):
        raise ValueError("invalid population, initial state or horizon")
    up_time = busy_time = failures = repairs = previous = 0
    down = initial_down
    for instant, kind in events:
        if type(instant) is not int or not previous <= instant < horizon:
            raise ValueError("events must be ordered inside [0, horizon)")
        elapsed = instant - previous
        up_time += elapsed * (population - down)
        busy_time += elapsed * (down != 0)
        if kind == "fail" and down < population:
            down += 1
            failures += 1
        elif kind == "repair" and down > 0:
            down -= 1
            repairs += 1
        else:
            raise ValueError("invalid transition")
        previous = instant
    up_time += (horizon - previous) * (population - down)
    busy_time += (horizon - previous) * (down != 0)
    return Exposure(failures, repairs, up_time, busy_time)


def main():
    fit_result = fit(3, 0, 10, [(2, "fail"), (3, "fail"), (5, "repair"), (7, "repair"), (9, "fail")])
    failure, repair = fit_result.rates()
    print(f"failures {fit_result.failures} in {fit_result.up_component_time} up-component ticks: "
          f"{failure:.6f} per component per tick")
    print(f"repairs {fit_result.repairs} in {fit_result.busy_repair_time} busy-server ticks: "
          f"{repair:.6f} per busy server per tick")


if __name__ == "__main__":
    main()
