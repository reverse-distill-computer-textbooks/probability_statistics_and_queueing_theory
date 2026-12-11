# 8. Testing claims against observations

## 8.1 Framing a test before looking at the data

Write a null hypothesis about the population or model, choose a statistic with a known or justified null reference distribution, and preselect a significance level α. A p-value is a probability under the null of a result at least as extreme by the prespecified rule, not the probability that the null is true. A type I error rejects a true null; a type II error fails to reject at a specified alternative. Power is one minus the type II error probability at that alternative, so it depends on the effect, sample size and variability.

Define operational and statistical criteria independently. In a benchmark, a 0.2 ms improvement on a 100 ms baseline may be highly significant at large n and still not justify a migration. Conversely, failing to detect a 5 ms regression with noisy samples does not establish equivalence. If the question is whether two systems are close enough, specify a margin and use a design and inference procedure for equivalence or noninferiority rather than a conventional equality test.

## 8.2 Comparing means

For a one-sample normal IID setting with unknown variance, T = (x̄ − μ₀)/(s/√n) follows a Student t distribution under the null. In a paired experiment, let each difference be new minus old latency under the same independently chosen workload; apply the one-sample procedure to those differences. For independent samples with plausibly different variances, use Welch's standard error √(s₁²/n₁ + s₂²/n₂) with its approximate degrees of freedom, not a pooled variance by default. Pick a one-sided alternative only if justified and chosen in advance.

Suppose 16 independent paired runs yield a mean change of −1.5 ms and a difference standard deviation of 2 ms. The error estimate is 0.5 ms, so t = −3; a two-sided 95% interval is approximately −2.57 to −0.43 ms. This supports a negative mean change, but the range is still compatible with a smaller improvement than a 1 ms business threshold. Unpaired analyses would throw away the pairing's control for workload differences.

## 8.3 Testing variability rather than average performance

For independent normal observations, (n−1)s²/σ₀² has a χ² distribution with n−1 degrees of freedom under a specified null variance. A ratio of two independent sample variances has an F distribution under equal normal population variances, with numerator and denominator degrees of freedom determined by their sample sizes. Use the appropriate tails; allowing either sample to become the numerator by inspection requires a corresponding tail treatment. These exact reference laws rely heavily on normality, so heavy-tailed response time or common pauses call for a more suitable design and method.

For a normal-source jitter approximation with n = 12 and s² = 9 ms² against a null variance of 4 ms², χ² = 11·9/4 = 24.75. Compare that statistic with χ²₁₁ quantiles, upper tail if only increased jitter is the prespecified concern. Do not infer a tail-latency percentile from this variance test.

## 8.4 Checking the shape of a probability model

A Pearson goodness-of-fit statistic sums (observed − expected)²/expected over mutually exclusive categories. Use it when bin counts and expected counts are meaningful, and choose bins independently of the observed deviations. Small expected counts can invalidate the asymptotic χ² approximation; merge categories according to principled rules or calibrate a simulation under the null. For k fixed categories and no estimated null parameters, ordinary independent multinomial counts give k−1 degrees of freedom; fitting parameters to the same data changes calibration.

For a fixed model predicting probabilities (0.25, 0.50, 0.25), an independently collected sample of 80 produces counts (14, 39, 27). Expectations are (20, 40, 20) and the statistic is 1.8 + 0.025 + 2.45 = 4.275. With 2 degrees of freedom and standard conditions, this is below the usual 5% cutoff of 5.991. It is not evidence that every feature of the model is correct: such broad bins can overlook a badly modeled upper tail. A CDF-based check can avoid arbitrary binning when a full continuous reference distribution is specified; if its parameters were fitted to these same observations, calibrate the reference distribution for that fitting procedure.

## 8.5 Reading the decision with its assumptions

Choose the test from the claim and the observation design: means address typical performance, variances address spread under a stated family, and goodness of fit checks whether an entire proposed distribution gives plausible data. Neither a small p-value nor a nonrejection replaces checking independence, model assumptions, effect magnitude and what units the result represents. If monitoring repeatedly or testing many builds, workloads or metrics, account for the opportunities to flag a false alarm. For example, 20 independent true-null tests at α = 0.05 give probability 1 − 0.95²⁰ ≈ 0.642 of at least one rejection. A Bonferroni threshold of 0.05/20 controls this familywise probability at no more than 0.05 without assuming independence, at the cost of lower power per test.

## Practice and answers

**Q.** A paired test with p = 0.08 fails to reject equality at 5%. May you certify the implementations equivalent?  
**A.** No. The data may be imprecise. Use an explicitly justified tolerance and a design able to distinguish equivalence at that tolerance.

**Q.** In a χ² goodness-of-fit check, may you choose categories after inspecting which boundaries give the largest statistic?  
**A.** Not with the usual reference law. That procedure selects an extreme statistic, and the calibration must account for selection.
