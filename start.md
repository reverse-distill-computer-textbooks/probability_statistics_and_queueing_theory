# Start here

This is an independent companion to Arnold O. Allen’s *Probability, Statistics, and Queueing Theory: With Computer Science Applications* ([Academic Press, 1978](https://www.sciencedirect.com/book/9780120510504/probability-statistics-and-queueing-theory), ISBN 978-0-12-051050-4). It follows the eight chapters and 39 numbered sections of the first edition, not the much expanded 1990 edition. The chapter numbers and hierarchy were cross-checked with photographs of [print page vii](https://i.ebayimg.com/images/g/q5wAAeSwRTBqtlCT/s-l1600.webp), [pages viii–ix](https://i.ebayimg.com/images/g/qWUAAeSwC7lqtlCT/s-l1600.webp), and [page x](https://i.ebayimg.com/images/g/m64AAeSwAWhqtlCU/s-l1600.webp). These are original explanations, worked examples, and review questions.

## Choose what is random

1. **Specify the sample space.** Decide whether you sample the system at a clock time, at an arrival, or after a departure. Those views need not agree.
2. **Choose the model boundary.** Know which jobs can arrive from outside and which recirculate or disappear from the pool while waiting. This changes which arrival rates are possible.
3. **Estimate from the matching denominator.** A rate per exposed machine-hour is not a rate per wall-clock hour. When a repair ends the down state, split queue time from active repair time if you want a service rate.

## Finite source lab

![A repair queue with a population-dependent failure rate and a capped service rate](images/finite-source.svg)

Suppose N identical machines fail independently at rate λ only while working. Repair workers act at rate μ each; c workers can repair concurrently. With n machines down, the up-jump rate is (N−n)λ and the down-jump rate is min(n,c)μ. Detailed balance gives each successive stationary weight by multiplying the previous weight by up(n−1)/down(n). Shifting the log weights before normalization keeps the largest weight in range.

The probability of all repairers busy at a random time is Σₙ≥c p(n). A failure sees a different distribution: the arriving-failure probability of n is proportional to p(n)(N−n)λ. For N=1, c=1, λ=1, μ=4, the repairer is busy 20% of time, but a failure **never waits**. It can only occur when the sole machine is up. For N=4 and c=2 the corresponding probabilities are about 19.37% and 10.76%.

Both implementations verify 576 parameter combinations against labelled-subset enumeration, plus the hand-checkable single-machine case and flow balance. This assumes identical exponential rate clocks and independent sources, no simultaneous failures, and a work-conserving repair station. It is not valid unchanged for correlated outages or a non-exponential repair process.

[Python finite source model](examples/finite_source.py) · [Rust finite source model](examples/finite_source.rs) · [Python enumeration checks](tests/test_finite_source.py)

## Exposure lab

In Chapter 7, the exposure for failure is the sum of working-machine time; for repair, it is the sum of busy-worker time. The paired examples count events only when observed and carry right-censored time up to the observation cutoff in the appropriate denominator. A machine working for the full window with no failure adds exposure, not an event. This makes the estimator comparable across observation windows with different populations and workloads. It assumes a constant hazard within each state; an event count divided by exposure is not a guarantee of independent failure or repair events, and zero exposure does not identify a rate.

[Python exposure estimator](examples/exposure.py) · [Rust exposure estimator](examples/exposure.rs) · [Python trace checks](tests/test_exposure.py)
