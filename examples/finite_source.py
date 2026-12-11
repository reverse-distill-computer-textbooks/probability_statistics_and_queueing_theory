"""Finite machine population, exponential failure/repair, identical repairers."""
from math import exp, isfinite, log


def stationary(machines: int, repairers: int, fail: float, repair: float):
    if not 1 <= repairers <= machines <= 10_000:
        raise ValueError("need 1 <= repairers <= machines <= 10000")
    if not (isfinite(fail) and isfinite(repair) and 0 < fail <= 1e100 and 0 < repair <= 1e100):
        raise ValueError("need strictly positive finite rates <= 1e100")
    weights = [0.0]
    log_ratio = log(fail) - log(repair)
    for n in range(1, machines + 1):
        weights.append(weights[-1] + log(machines-n+1) - log(min(n,repairers)) + log_ratio)
    top = max(weights)
    scaled = [exp(w-top) for w in weights]
    total = sum(scaled)
    return [w / total for w in scaled]


def views(machines, repairers, fail, repair):
    p = stationary(machines, repairers, fail, repair)
    # A failure observes the pre-jump queue; its event rate depends on state.
    arrival_weights = [(machines-n)*w for n,w in enumerate(p)]
    active = sum(arrival_weights)
    if active == 0:
        raise ValueError("availability underflow; rescale model parameters")
    return (sum(p[repairers:]), sum(arrival_weights[repairers:])/active, fail*active)


if __name__ == "__main__":
    print("population repairers time_busy arrival_wait failures/time")
    for n,c in [(1,1),(2,1),(4,1),(4,2),(8,2)]:
        busy, wait, flow = views(n,c,1,4)
        print(f"{n:10} {c:9} {busy:9.6f} {wait:12.6f} {flow:13.6f}")
