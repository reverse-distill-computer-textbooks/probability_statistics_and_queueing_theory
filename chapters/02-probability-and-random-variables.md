# 2. Probability and random variables

## Introduction

An event says what happened; a random variable puts a measured value on each outcome. The distinction matters when the experiment generates more information than the final metric retains. A file read, for example, has a path through the storage stack, a completion time, and a result status. A miss indicator throws away most of those details, which is useful for estimating miss rates but insufficient for reconstructing conditional latency.

## 2.1 Outcomes and events

Choose a sample space Ω and define events as subsets of outcomes. For two successive cache probes, Ω = {HH, HM, MH, MM}, where H is a hit. “At least one miss” contains three outcomes, but not necessarily 3/4 of the probability. A finite list of outcomes is not a reason to make them equally likely. Use complements to simplify “at least one” calculations: it is the opposite of HH.

## 2.2 Assigning probability mass

A probability measure is nonnegative, assigns mass 1 to Ω, and adds over disjoint events. If events overlap, P(A ∪ B) = P(A) + P(B) − P(A ∩ B). If 8% of jobs wait on CPU, 5% wait on disk, and 2% wait on both, 11% wait on either. Only 9% wait on exactly one. This prevents duplicate accounting across counters that describe the same job population.

## 2.3 Counting without listing outcomes

Use n!/(n−r)! for ordered selections of r distinct items out of n, and C(n,r) = n!/[r!(n−r)!] when order is irrelevant. In a uniform sample of three machines out of eight, two of which use an older controller, the probability that both older machines are chosen is C(2,2)C(6,1)/C(8,3) = 6/56. If selection favors busy machines, the uniform counting argument no longer applies.

## 2.4 Conditioning and independence

For P(B) > 0, P(A | B) = P(A ∩ B)/P(B). Independence means P(A ∩ B) = P(A)P(B), not that A and B are mutually exclusive. If 20% of requests use a remote path and 12% of remote requests retry, the joint probability is 0.024. If 2% of local requests retry, overall retry probability is 0.024 + 0.8 × 0.02 = 0.04, so 60% of retries come from the remote path. The rate among retries is not the retry rate among remote requests.

## 2.5 Turning outcomes into values

A discrete variable is described by its point masses; a continuous density must be integrated over intervals. The cumulative distribution F(x) = P(X ≤ x) works in either setting and jumps at atoms. If 70% of RPCs finish in exactly 1 tick and the rest in exactly 4, F(2) = 0.7 and P(X > 1) = 0.3. At a deadline equal to 1, P(X ≥ 1) and P(X > 1) differ drastically.

## 2.6 Location and spread

The mean E[X] reports expected cost per operation, and Var(X) = E[(X−E[X])²] measures squared spread. For the 1-or-4 tick RPC, E[X] = 1.9 and Var(X) = 0.7 × 0.3 × 3² = 1.89 tick². Multiplying all durations by 10 multiplies their mean and standard deviation by 10 but their variance by 100. A median or deadline percentile answers a different question and may not move when rare costs worsen.

## 2.7 Joint behavior

The joint mass or density determines marginals and covariances. Let X and Y indicate whether two requests miss in a shared warm/cold regime. If the cold regime occurs one quarter of the time and both miss exactly in that regime, P(X=1,Y=1) = 1/4, not 1/16. Their covariance is 1/4 − 1/16 = 3/16, so Var(X+Y) is 3/4 rather than the 3/8 obtained by assuming independent misses. Adding means does not require independence; adding variances without covariance terms does.

## 2.8 Expected value after observing a condition

Compute means within meaningful classes and average them with their actual class probabilities. If 90% of requests hit with mean latency 2 ms and misses average 32 ms, E[L] = 0.9 × 2 + 0.1 × 32 = 5 ms. The law of total variance separates the expected within-class variance from the between-class variance of those conditional means. Even fixed latencies within each class would leave overall variance 0.9 × 0.1 × (32−2)² = 81 ms².

## 2.9 Using transforms to simplify sums

For nonnegative integer counts, G(z) = E[zˣ] packages probabilities as coefficients; for nonnegative durations, L(s) = E[e⁻ˢˣ] packages the distribution into a Laplace–Stieltjes transform. Independent sums multiply transforms. Two independent stages each emitting one request with probability 1/4 have total-count generating function (3/4 + z/4)², giving probabilities 9/16, 6/16, and 1/16. If the stages share a failure mode, multiplication can give the wrong count law.

## 2.10 Bounds when a full distribution is unknown

Markov's inequality gives P(X ≥ a) ≤ E[X]/a for X ≥ 0 and a > 0. Chebyshev gives P(|X−μ| ≥ kσ) ≤ 1/k² for σ > 0. With mean latency 5 ms and standard deviation 2 ms, the one-sided event L ≥ 15 ms is contained in the event |L−5| ≥ 10, so its probability is at most 0.04 by Chebyshev; Markov gives the weaker 1/3. A valid bound need not be tight enough for a service-level promise.

## 2.11 Review: match the abstraction to the question

Use an event for a deadline, a conditional distribution for behavior by request type, and a joint distribution for common-cause bursts. Moments are compact but can hide multimodality. Replace a detailed law with an inequality only when the loss of sharpness still lets you make the decision.

## Practice and answers

**Q.** Two workers share a machine that is degraded 10% of the time. Both are slow exactly when the machine is degraded. What is the chance that at least one is slow?

**A.** 0.10, not 0.19; both events describe the same condition. Independence would overstate the chance of at least one slow worker and understate the chance that both are slow.

**Q.** If one stage takes E[X] = 4 ms and the next E[Y] = 6 ms, can the total mean be found before learning how the stages depend on one another?

**A.** Yes, it is 10 ms by linearity. Computing the variance of the total still requires their covariance.
