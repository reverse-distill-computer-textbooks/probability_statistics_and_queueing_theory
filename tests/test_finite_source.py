from itertools import product
from math import factorial, prod
import unittest

from examples.finite_source import stationary, views


class FiniteSourceTests(unittest.TestCase):
    def test_against_labelled_subset_weights(self):
        for n in range(1, 9):
            for c, a, b in product(range(1,n+1), [.25,1,2,4], [.125,.5,1,4]):
                # Enumerate individual machine-down sets instead of a count recurrence.
                bins = [0.0]*(n+1)
                for mask in range(1<<n):
                    k = mask.bit_count()
                    bins[k] += factorial(k)*(a/b)**k/prod(min(j,c) for j in range(1,k+1))
                total = sum(bins)
                p = stationary(n,c,a,b)
                for value, reference in zip(p,bins):
                    self.assertAlmostEqual(value, reference/total, places=12)
                busy, wait, flow = views(n,c,a,b)
                self.assertAlmostEqual(sum(min(k,c)*w*b for k,w in enumerate(p)),flow)
                self.assertAlmostEqual(busy, sum(bins[c:])/total)
                self.assertAlmostEqual(wait, sum((n-k)*bins[k] for k in range(c,n+1))
                                       / sum((n-k)*bins[k] for k in range(n+1)))

    def test_one_machine_and_invalid(self):
        self.assertEqual(views(1,1,1,1),(0.5,0.0,0.5))
        for args in [(0,1,1,1),(2,3,1,1),(2,1,0,1),(2,1,float("nan"),1)]:
            with self.assertRaises(ValueError):
                stationary(*args)
