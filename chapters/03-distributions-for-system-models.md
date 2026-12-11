# 3. Distributions for system models

## Introduction

A named distribution is a model, not a property proven by matching a mean. Select one from the mechanism first, then check whether it reproduces the variability and tail behavior relevant to the decision. A count in a monitoring interval and an elapsed time from the same system generally require different distributions.

## 3.1 Discrete laws for counts and trial numbers

Use a binomial law for successes in a fixed number of independent trials with the same probability, and a geometric law for the trial count until the first success. Use a Poisson count for independent stationary arrivals over a fixed window under the Poisson model. With four independent jobs each failing with probability 0.1, the chance of at least one failure is 1 − 0.9⁴ = 0.3439. With a common outage that makes all four fail together 10% of the time, the same per-job failure rates give an “at least one” probability of just 0.1. For geometric variables, state whether a first-attempt success is represented by 1 trial or 0 prior failures.

## 3.2 Continuous laws for timings

A uniform interval is useful as a bounded input model when equal-length subintervals are considered equally likely. An exponential clock with rate λ has survival e⁻λᵗ and mean 1/λ. Its lack of memory means remaining time conditional on surviving t has the same distribution as a fresh clock. With λ = 0.5/ms, conditional probability of another 3 ms after already waiting 2 ms is e⁻¹·⁵ ≈ 0.223. That memoryless assumption is often wrong for deterministic timeouts, jobs with distinct phases, and mixed short/long workloads. An Erlang law adds independent exponential stages with the same rate; a hyperexponential mixture instead chooses one of several rates and can model much greater variability.

## 3.3 Why averages may look normal

For independent identically distributed observations with finite positive variance, the classical central limit theorem says a centered, standardized sample mean approaches a standard normal distribution as the sample size grows. Suppose per-run costs have mean 20 ms and standard deviation 8 ms, and 64 runs are genuinely independent. The mean has standard deviation 1 ms, so 22 ms is two standard errors above the mean. Neither the raw measurements nor their maximum need look normal. Autocorrelation, very heavy tails, or nonstationarity can make that approximation or standard error misleading.

## 3.4 Review: inspect the mechanism and check the fit

Start with the support: integer counts, bounded time, or unbounded nonnegative duration. Next test assumptions that change the result, such as equal success probabilities, independence, or constant hazard. For an arrival rate of two per second under a Poisson model, a one-second interval has no arrivals with probability e⁻² ≈ 0.135. If the trace exhibits many long blank intervals and bursts, using only the rate discards the evidence that matters for queueing.

## Practice and answers

**Q.** Equal-rate exponential phases appear in two candidate service models. One job must complete both phases; the other selects exactly one of two phases at random. Is the variance of those two job times the same?

**A.** No. If the rate is λ, completing both phases sums independent durations and has mean 2/λ and variance 2/λ². Choosing one of two identical exponential laws leaves mean 1/λ and variance 1/λ². A serial stage and a mixture are different operations.

**Q.** A benchmark logs ten million successive requests in one run. Can it claim the precision of ten million independent experiments?

**A.** Not without evidence for that experimental unit and dependence structure. Cache state, shared queues, and thermal behavior can couple adjacent requests. Independent runs, batching after warm-up, or an explicit dependence model may be needed.
