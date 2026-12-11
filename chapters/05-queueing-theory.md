# 5. Queueing theory: choosing a single-station model

## Introduction

Queueing quantities are meaningful only after you declare the boundary. For a service desk, time in system includes waiting and active service, while queueing delay excludes service. At a finite buffer, count offered, admitted, and completed jobs separately. The relevant flow in Little’s law is the flow of the population whose residence you measured.

## 5.1 Specify a queue before solving it

Describe how jobs arrive, the service distribution and number of servers, the admission capacity, and the service order. M/M/1 describes Poisson arrivals, exponential service, and one server; a separate capacity field, such as K in M/M/1/K, normally counts jobs in service too. First-come first-served is not implied by the letter M and should be stated. A second queue at an upstream source is outside your boundary unless you include it explicitly.

Example: if 120 jobs/s are offered, 20 are rejected, 100 finish and an average of 5 admitted jobs are inside the boundary in a stationary regime, the mean residence is 5/100 = 0.05 s. Dividing by 120 would count jobs that never joined. If offered arrivals see a different state distribution than a random time observer, it is not valid to infer the 20 rejects from the time-full fraction alone.

## 5.2 When occupancy alone is a birth-and-death chain

For an M/M/1 with infinite waiting room, λ < μ is necessary for a finite stationary distribution: πₙ = (1−ρ)ρⁿ with ρ = λ/μ. The mean number is ρ/(1−ρ), and E[T] = 1/(μ−λ). An M/M/c system has total departure rate min(n,c)μ instead of μ; the relevant traffic ratio for large occupancy is λ/(cμ). Forgetting idle servers overstates the low-occupancy departure rate.

With λ = 8 and μ = 10 jobs/s, a single server is busy 80% of the time and mean residence is 0.5 s, of which 0.1 s is mean service. Raising arrivals to 9 jobs/s doubles the mean residence to 1 s although load only moves from 80% to 90%. This steep rise explains why an apparently small amount of headroom matters. A finite buffer can have a stationary distribution even when offered λ > μ, but it pays through losses rather than unlimited growth.

## 5.3 Sample at service completions when service is not exponential

For first-come first-served M/G/1, just after each departure let D count remaining jobs. The next count is max(D−1,0) + A, where A is the number of arrivals during the next service. When D = 0, wait for the next arrival to start service, and do not count that very arrival among A. If arrivals are Poisson and service durations are independent, the conditional count A given a service of duration s is Poisson with mean λs. The embedded chain avoids carrying remaining service time while still retaining the service distribution through this mixed count.

For stable FCFS M/G/1, mean queueing delay is λE[S²]/(2(1−ρ)), where ρ = λE[S]. At λ = 0.5/s and mean service 1 s, deterministic service gives delay 0.5 s, while exponential service gives 1 s. The mean offered load is identical; the residual service seen by arrivals is not. This result does not apply unchanged to arbitrary arrival processes, correlated service, or priority scheduling.

## 5.4 Priority classes in an M/G/1

Distinguish nonpreemptive priority (a started job continues) from preemptive resume (a high-priority arrival suspends low-priority work that later continues). Under nonpreemptive strict priority, assume independent Poisson arrivals by class, independent service times within class, FCFS within each class, finite second moments, and total load < 1. Write ρᵢ = λᵢE[Sᵢ], with class 1 highest priority. The residual work term is W₀ = ΣλᵢE[Sᵢ²]/2. Then mean waiting for class i is W₀ divided by (1−Σⱼ₍ⱼ≤ᵢ₎ρⱼ)(1−Σⱼ₍ⱼ<ᵢ₎ρⱼ). In particular, even the highest class cannot displace residual work in service.

For deterministic 1 s jobs with arrival rates 0.2/s and 0.3/s, W₀ = 0.25 s; mean waits are 0.3125 s for the high class and 0.625 s for the low class. Compare per-class waits and tail objectives, not just overall mean. Upgrade to a preemption model only if suspension is allowed and its overhead and progress-loss semantics are clear.

## 5.5 Approximating a queue when shortcuts fail

An approximation is a way to bound design risk, not evidence that the assumed model is true. For a stable renewal-arrival, independent-service, FCFS GI/G/1, a heavy-traffic-inspired estimate is E[Wq] ≈ [ρ/(1−ρ)] [(cₐ²+cₛ²)/2] E[S]. The squared coefficients of variation summarize arrival and service variability. With ρ = 0.8, unit mean service, cₐ² = 2, and cₛ² = 0.5, it estimates 5 time units. Two distributions with the same moments can still have different percentiles. Validate at several loads and with alternative plausible workload shapes if a provisioning choice is close.

## 5.6 A practical model-selection check

Start with conservation and utilization. Use an occupancy chain for memoryless adjacent transitions, a departure-epoch chain if an embedded clock restores tractability, and class-aware models when different service guarantees matter. For nonstationary traffic or a percentile near a decision threshold, compare the estimate to a measured or simulated trace.

## Original practice

**Q.** Why does the M/D/1 wait less than the M/M/1 in the example even though utilization is equal?  
**A.** Deterministic service has a smaller second moment, so arrivals see less expected remaining service and the mean queueing delay falls.

**Q.** At 90% utilization, can a higher scheduling priority raise total capacity?  
**A.** Not for this work-conserving single server with the same jobs and zero switching overhead. It can redistribute waiting across classes.

## Source orientation

The printed chapter closes with exercises and references. The examples here use new data and are meant to check when the formulas apply.
