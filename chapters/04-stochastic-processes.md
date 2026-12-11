# 4. Stochastic processes: tracking the system through time

## Introduction

A histogram can tell you how often a disk is busy, but not whether busy periods arrive in long bursts. To answer a question about sequences, specify a process: a family of random variables indexed by time, with a joint law for what happens across that time axis. This chapter turns event histories into Poisson processes, queue-occupancy chains, and finite-state models. Rates and probability distributions describe different things: 4 events/s is a rate, while 0.4 is a probability.

## 4.1 Time, state, and process assumptions

A realization is one observed trajectory, such as the sequence of queue lengths recorded at millisecond boundaries. The time index and state space can independently be discrete or continuous. For example, a queue occupancy changes in continuous time but takes integer values, whereas samples of analog voltage may live on a discrete time grid and a continuous amplitude axis.

Stationarity is invariance under shifting the time origin; one-time histograms alone cannot establish it. The Markov property instead says that the conditional future given the past depends only on the current state. A process may be Markov without being stationary, as when an empty system is started at time zero. A queue length with a deterministic service time is generally not Markov in continuous time: the time remaining on the current job matters. Adding the residual service time restores the missing state information in this example. Make this state decision before assuming a matrix solver applies.

## 4.2 Counting events with the Poisson model

A homogeneous Poisson process of rate λ has independent increments; the count over an interval of length t has mean and variance λt and is Poisson distributed. The time to the next arrival is exponential because P(T > t) equals the probability of observing zero arrivals, exp(−λt). By contrast, a count trace with long silent periods and clusters may have the right mean but the wrong independent-increment assumption.

For λ = 4/s and t = 0.25 s, the probability of at least two arrivals is 1 − exp(−1)(1 + 1), approximately 0.2642. Independent streams with rates 1/s and 3/s combine to this 4/s stream; splitting one Poisson stream by independent fixed-probability labels gives independent Poisson streams. Splitting by a backlog-dependent dispatch policy does not meet that hypothesis.

## 4.3 Neighbor-to-neighbor jumps in continuous time

A birth-and-death chain jumps from n to n+1 at rate λₙ or to n−1 at rate μₙ. Form the stationary weights using w₀ = 1 and wₙ₊₁ = wₙ λₙ/μₙ₊₁; then normalize when the weights have finite sum. This follows from balancing probability flux across each cut between adjacent states. The denominator is the *reverse* transition out of n+1, not the downward rate out of n.

As a small test, take capacity two, arrivals of rate 2/s whenever n < 2, and a single server of rate 3/s when n > 0. The weights are 1, 2/3, 4/9; the probabilities are 9/19, 6/19, 4/19. Mean service throughput is 3(1 − 9/19) = 30/19 jobs/s, equal to the admitted rate 2(1 − 4/19). This method is appropriate for adjacent-rate models, not queues admitting whole batches at once without changing the model.

## 4.4 Markov chains and the choice of observation clock

At discrete steps, write a row distribution p and a row-stochastic transition matrix P. The next row is pP; a stationary distribution satisfies πP = π. In continuous time, the generator Q has off-diagonal transition rates and rows summing to zero; solve πQ = 0 with probabilities summing to one. If observing only actual jumps, holding times disappear and the resulting embedded chain generally has different stationary weights.

For a two-state component, let up→down occur at rate 2/h and down→up at 6/h. Actual jumps alternate, so half the jumps arrive at each state. The time fraction up is instead 6/(2+6) = 0.75 because up visits last longer on average. For a discrete periodic chain such as strict alternation, starting in a single state need not give convergence at all, even though a stationary distribution exists.

## 4.5 Putting the process models together

Ask what clock produced the data, what state determines future transitions, and whether the intended result is transient, time-average, or event-average. Prefer the simplest state description that preserves the important dependence; verify it against independent measurements rather than adding states just to fit every fluctuation.

## Original practice

**Q.** A finite-state simulation starts empty. Does the Markov property justify using stationary probabilities for the first second?  
**A.** No. Compute the transient row from the empty start, or justify a warm-up and check that its choice does not dominate the estimate.

**Q.** Two occupancy traces spend 10% of time at capacity. Must they have the same burstiness?  
**A.** No. One might have isolated saturations and another long clusters; their joint laws and the waits experienced by jobs can differ.

## Source orientation

Chapter 4's original exercises and references follow its summary. These worked examples are independent, not copies of those exercises.
