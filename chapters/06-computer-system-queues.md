# 6. Queueing models of computer systems

## 6.1 Start with the workload boundary

An externally fed service and a machine with a fixed population of requesters behave differently. In the former, a producer can keep issuing work regardless of backlog; in the latter, a requester waiting for a response is unavailable to start another request. Choose a model by this feedback relationship, not merely by the number of clients written in a deployment diagram.

Report the performance metric at its boundary: throughput per completed request rather than internal device visits, time in the backend rather than user think time, and utilization by device. The [finite-source lab](../start.md#finite-source-lab) makes the difference between observations at arrivals and at random times explicit.

## 6.2 Open models with an effectively inexhaustible source

“Infinite” here describes the available source population. It does not mean infinite servers or unlimited memory. A front end fed by a large outside population can be modeled with an arrival rate chosen externally. A completion can still lead to several device visits, so device arrival rate need not equal the input rate.

Suppose 2 requests/s enter a backend. Each job requires one CPU visit and averages three disk visits. The CPU service demand is 0.15 s per visit, and disk service takes 0.10 s per visit. CPU utilization is 2 × 1 × 0.15 = 0.30 and disk utilization is 2 × 3 × 0.10 = 0.60. The disk is the bottleneck at these visit ratios; demand 0.30 s per request sets a nominal rate ceiling of 3.33 requests/s. This is an operational bound, not a guarantee on latency. Do not apply separate M/M/1 standard delays to the two stations unless the input and routing assumptions justify it.

## 6.3 Closed models with a bounded source population

In a finite-source repair model with N machines, k stopped machines generate no new failures, so the failure rate when k are stopped is (N−k)λ. With one exponential repair server of rate μ, balance gives weights wₖ = wₖ₋₁(N−k+1)λ/μ. The same structure fits one outstanding request per interactive terminal when think times are exponential and only thinking terminals can generate a request. “All users backed up” is a valid state; in that state there are no new arrivals.

For N = 2 and λ = μ = 1, the occupancy weights for 0, 1, and 2 stopped machines are 1, 2, 2. A random observer sees the repair server busy 4/5 of the time. An arriving failure sees the server busy only 1/2 of the time: failure epochs are weighted by the state-specific intensities 2, 1, and 0, not by equal observation time. Throughput is 4/5 jobs per time unit and mean stopped count is 6/5, so mean repair-system residence is (6/5)/(4/5) = 1.5 time units.

In a closed interactive system the same population circulates. If N is the number of terminals, X the completed cycles/s, R mean response and Z mean think time, cycle conservation gives N = X(R+Z) under stationarity. At fixed N, a slower backend can reduce measured throughput and thus its own offered workload. That is why a closed load test can mask how an open service behaves under overload.

## 6.4 Read the output in the context of the model

Compare open and closed runs at workload parameters that mean the same thing. A fixed 50 clients is not a fixed number of requests per second. Under the closed response-time law, adding terminals ultimately mostly increases residence because throughput cannot exceed the slowest resource's service capacity. State assumptions and test against observed queue lengths, device visits per completion, and sustained throughput as separate diagnostics.

## Original practice

**Q.** Ten clients each issue a new request only after the previous reply and 1 s of thinking. Measured throughput is 4 requests/s. What mean response does the model imply?  
**A.** R = N/X − Z = 10/4 − 1 = 1.5 s. This assumes one outstanding request per client and counts the whole request/think cycle.

**Q.** Why cannot all-stopped machines be seen by an arriving failure in the two-machine example?  
**A.** When both are already stopped neither can fail anew; that state has a positive time fraction but zero failure intensity.

## Source orientation

Refer to the 1978 chapter for its original references and problems. The finite-source check and resource-demand example above use independent fixtures.
