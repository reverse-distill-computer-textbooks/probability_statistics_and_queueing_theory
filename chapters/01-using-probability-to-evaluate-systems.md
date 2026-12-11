# 1. Using probability to evaluate systems

A computer system delivers variable outcomes even when its hardware and software are unchanged. Requests arrive in bursts, jobs take unequal amounts of service, and some runs begin with a backlog. Allen's first-edition program connects three questions: how to describe uncertainty, how resource contention turns that uncertainty into delay, and how to estimate the quantities in a model from finite observations.

Start with a decision rather than a distribution. If the decision is whether to add a worker, record the number of arrivals, elapsed observation time, service time exclusive of waiting, and the fraction of arrivals that cross a deadline. The mean elapsed response time cannot substitute for mean service time: using it as a service demand counts congestion twice.

**Worked case.** A worker sees 18 completions in 60 seconds and is busy for 36 seconds. Over this window, throughput is 0.3 completions/s and utilization is 0.6. If the work behind these counts is aligned and essentially none straddles the endpoints, the observed demand is about 36/18 = 2 seconds/completion. This is a useful measurement identity, not proof that the interarrival and service distributions are exponential. A burst of 12 arrivals in one second can produce a long queue despite the same average rate.

**Q.** What would distinguish a bad queueing model from a noisily estimated one?

**A.** Replicate under comparable workload to assess sampling variation, then inspect the assumptions. If independent measurement windows agree on the arrival rate but arrivals cluster far more than the fitted model predicts, additional windows alone will not make the structural assumption correct.
