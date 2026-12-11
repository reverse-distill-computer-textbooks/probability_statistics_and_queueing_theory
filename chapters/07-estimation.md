# 7. Estimating quantities from measured runs

## Introduction

A queue model calls its inputs λ, μ, and perhaps a service-time variance. None of these symbols arrives in a trace. The analyst must say what was observed, what remained unobserved, and what assumptions connect the two to a parameter. An estimate of λ from offered arrivals is not, in general, an estimate of admitted throughput.

## 7.1 Choosing and evaluating an estimator

An estimator is the rule computed on random data; the estimate is its value on the observed data. Bias is E[θ̂] − θ, and mean squared error is variance plus squared bias. An unbiased estimator can still be unreliable on a small sample, and a deliberately biased estimator can reduce prediction error by reducing variance. In systems work, the estimator should also match the decision: a mean service requirement is useful in a utilization equation; it is not a substitute for a high latency quantile.

For IID observations with finite variance, the sample mean estimates the population mean and has variance σ²/n. To estimate the variance with the mean fitted from those same data, divide the sum of squared residuals by n−1 rather than n. For four service measurements of 2, 4, 4 and 6 ms, the estimated mean is 4 ms and the unbiased sample variance is 8/3 ms². Those four observations are not four independent replications if they were produced by one shared pause or by one request that fanned out to four tasks.

A useful distinction: likelihood describes the observed data as a function of the proposed parameter, whereas a method-of-moments estimate matches a sample moment to its model counterpart. For complete IID exponential service durations Sᵢ, both approaches give μ̂ = n/ΣSᵢ. In this model μ̂ is generally upward biased at finite n: the reciprocal of an unbiased mean estimate need not itself be unbiased.

## 7.2 Attaching uncertainty to an estimate

A confidence interval specifies a method whose intervals cover the fixed parameter at a stated frequency under repeated sampling from the assumed model. It does not give the probability that a particular future observation falls into the interval, nor does it attach a probability to a fixed parameter after the endpoints are computed. For a normal IID sample with unknown variance, a two-sided interval for the mean is x̄ ± t₁₋α/₂,ₙ₋₁ · s/√n. With 25 independent runs, mean 12 ms and s = 2 ms, the approximate 95% interval is 12 ± 2.064(0.4), or 11.17–12.83 ms.

The interval can be misleadingly narrow if correlated per-request data are treated as independent runs. If comparing two versions on the same independently sampled workloads, analyze the paired differences to remove shared workload variation. No interval formula corrects a run plan that ignores warm-up, changes the workload selection halfway through, or samples only successful requests.

## 7.3 Measuring parameters at the right boundary

For a homogeneous Poisson stream observed for T seconds, λ̂ = A/T from A counted arrivals, including rejected arrivals if the target is the offered rate. For a server, measure service demand from busy time, not from time spent waiting. If service is modeled as exponential, completed service events D divided by total service exposure B is the likelihood rate estimate when exposure correctly includes censored intervals. Divide by total wall time only when estimating achieved output rate. If a pool has multiple simultaneously active servers, sum busy-server seconds for service exposure.

For example, a one-server window of 300 s contains 120 offered arrivals, admits 105, completes 102 and accrues 204 busy seconds. The offered rate is 0.40/s, admitted rate 0.35/s, achieved throughput 0.34/s, and the exposure-based service rate estimate 0.50/s. In this window utilization is 0.68. The change in in-system count is +3, assuming no cancellations or other departures. A rate model fitted to this short window does not establish stationarity. Record censored work explicitly, and fit distributions separately if service requirements differ substantially by class.

## 7.4 What an estimate must travel with

Record what was measured, observational units, exposure, censoring, selection rules, uncertainty and units alongside the point estimate. Verify flow balance before extrapolating. A model that treats retries as new independent work can double-count demand or understate uncertainty when retries are clustered around the same incident.

## Practice and answers

**Q.** You observe arrivals for 200 s, including 80 arrivals accepted and 20 rejected. What rate should be used to model offered load?  
**A.** 100/200 = 0.50/s. Accepted flow is 0.40/s; neither number by itself determines departure throughput over the same finite window.

**Q.** Why would you collect 30 independent warm runs rather than 30,000 adjacent requests on one run to estimate between-run reproducibility?  
**A.** The independent unit for between-run uncertainty is a run. Requests from one run can estimate properties of that run, but they do not sample variation across environments or independently initialized runs.

[Exposure lab](../start.md#exposure-lab): estimate the two rates independently from a right-censored event trace.
