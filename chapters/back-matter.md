# References and appendices

The 1978 print contents close with three appendices, a selected-answer section, and an index. These notes explain how to use that material; they do not reproduce tables, programs, or answer keys.

## Appendix A: Reading statistical tables (p. 323)

Check whether a table reports cumulative probability or upper-tail area, and which column convention it uses. In a symmetric continuous reference distribution, a two-sided 5% significance level divides into two 2.5% tails, so the upper critical value is the 97.5th percentile. A χ² distribution is not symmetric: calculate lower and upper quantiles separately. State degrees of freedom before reading either table.

## Appendix B: APL computation and references (pp. 337, 349)

Read an array-oriented program by identifying its input shapes, transformations, reduction axis and reported units. For instance, when a matrix holds repeated response times with one row per configuration, a reduction across repetitions produces one mean per configuration. Flattening the matrix first pools distinct populations. The original programs and references belong to the book; the linked Python and Rust labs in this guide are new implementations of selected ideas, not transcriptions.

## Appendix C: Queueing definitions and formulas (p. 350)

Match the queue assumptions before applying a reference identity. Little's law L = XW relates mean population, throughput and mean residence time measured for the same system boundary and population, subject to the long-run averages existing. A blocked arrival is not part of the admitted population. The conventional M/M/1 stationary mean response 1/(μ−λ) requires an infinite-buffer stable single-server model with Poisson arrivals and exponential service; it is not an overload prediction for a finite buffer or finite-source model.

## Selected numerical answers and index (pp. 384, 387)

Use the book's numerical answers to check your own derivations and its index to find definitions in the primary text. Use this companion's independent chapter self-checks for practice. If a numerical result differs, compare interpretation, units, and rounding before suspecting the calculation.
