# A · Mathematical Background

## A.1 Comparing resource growth

State which input size and computation model you use. A comparison count can illuminate scaling while ignoring cache behavior; retain empirical measurements for the actual workload.

### A.1.1 Bounds and dominant terms

O(g) bounds eventual growth above up to a constant, Ω(g) bounds it below, and Θ(g) gives both. A quadratic term eventually dominates linear terms, but a Θ(n²) algorithm may still beat a Θ(n log n) implementation at very small sizes.

### A.1.2 Efficient verification versus efficient solution

NP comprises decision problems whose yes certificates can be verified in polynomial time. NP-hardness comes from reductions and is not the same as having a proven exponential runtime; whether P equals NP is unresolved.

## A.2 Vectors and matrices as shape contracts

A matrix can map vectors between feature spaces. For A of size m×n and x in Rⁿ, Ax is in Rᵐ. A covariance matrix is symmetric and positive semidefinite; it can be singular when one feature duplicates another. Solve linear systems directly rather than explicitly constructing an inverse when possible.

## A.3 Probability laws and parameters

A probability mass function sums to one; a density integrates to one and may exceed one at a point. E and Var summarize different aspects of a distribution; correlation alone does not determine the joint law. Choose distributions by support and assumptions as well as fit.

## Original practice check

Can T(n)=4n²+2n be O(n³) and Θ(n²) at the same time?

**Answer:** Yes. O(n³) is a loose eventual upper bound; Θ(n²) specifies tight growth up to constants.

[Edition and section-order reference: AIMA 4th US edition](https://aima.cs.berkeley.edu/contents.html)
