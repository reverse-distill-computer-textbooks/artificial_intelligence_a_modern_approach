# A · Mathematical Background

**Learning outcomes.** After this appendix you should be able to:

- prove or refute statements such as f(n) ∈ O(g(n)) using the formal definitions, and count the operations of simple algorithms;
- explain P, NP, NP-complete, NP-hard, co-NP and PSPACE, and how reductions are used;
- carry out vector and matrix operations (dot product, norm, product, transpose, inverse, determinant) and solve a linear system by Gaussian elimination;
- use discrete and continuous distributions (pmf, pdf, cdf), compute expectations and variances, evaluate a Gaussian, and apply the central limit theorem.

## A.1 Comparing resource growth

**Asymptotic analysis** describes how an algorithm’s running time T(n) (or memory) grows with input size n, ignoring constant factors and small inputs. State which input size and computation model you use (e.g. “n = number of nodes; each comparison costs 1”). A comparison count can illuminate scaling while ignoring cache behaviour; retain empirical measurements for the actual workload.

Counting example: summing a list of n numbers with a loop does about 2n + 2 basic steps (initialise, then one add and one loop test per element), so T(n) ∈ O(n). Comparing every pair of n items performs n(n − 1)/2 comparisons (45 for n = 10), so T(n) ∈ O(n²).

### A.1.1 Bounds and dominant terms

Formal definitions (f, g nonnegative functions of n):

```text
f ∈ O(g)  ⇔  ∃ k > 0, n₀ such that  f(n) ≤ k·g(n)  for all n > n₀      (upper bound)
f ∈ Ω(g)  ⇔  ∃ k > 0, n₀ such that  f(n) ≥ k·g(n)  for all n > n₀      (lower bound)
f ∈ Θ(g)  ⇔  f ∈ O(g) and f ∈ Ω(g)                                     (tight bound)
```

Useful rules: constants drop (O(5n) = O(n)); sums take the largest term (O(n² + n) = O(n²)); logs of different bases differ by a constant (log₂ n = log₁₀ n / log₁₀ 2), so O(log n) needs no base; the usual hierarchy is

```text
1 ≺ log n ≺ √n ≺ n ≺ n log n ≺ n² ≺ n³ ≺ 2ⁿ ≺ n! ≺ nⁿ
```

Distinguish **worst-case**, **average-case** (expected under an input distribution) and **amortised** (averaged over a sequence of operations) analysis. A quadratic term eventually dominates linear terms, but a Θ(n²) algorithm may still beat a Θ(n log n) implementation at small sizes: n² beats 100·n·log₂ n until n ≈ 997.

### A.1.2 Efficient verification versus efficient solution

- **P**: decision problems solvable in time polynomial in the input size (O(nᵏ) for some fixed k). These are usually considered “easy”.
- **NP**: decision problems whose *yes* instances have a **certificate** checkable in polynomial time (equivalently, solvable in polynomial time by a nondeterministic machine that guesses the certificate). Example: propositional satisfiability (SAT): the certificate is a truth assignment, and checking it takes time linear in the formula size. P ⊆ NP.
- A **polynomial-time reduction** from problem A to problem B turns any instance of A into an instance of B with the same answer, in polynomial time. Then B is at least as hard as A.
- **NP-hard**: every NP problem reduces to it. **NP-complete**: NP-hard and in NP. SAT was the first problem shown NP-complete (Cook’s theorem); 3-SAT, graph colouring, Hamiltonian cycle and many planning and CSP problems are NP-complete.
- **co-NP**: problems whose *no* instances have short certificates (e.g. “is this formula unsatisfiable?”, i.e. validity checking).
- **#P**: counting the solutions (e.g. number of satisfying assignments; exact inference in Bayesian networks is #P-hard). **PSPACE**: solvable with polynomial memory (e.g. many planning and two-player game problems); P ⊆ NP ⊆ PSPACE.

NP-hardness comes from reductions and is not the same as having a proven exponential runtime; whether P = NP is unresolved, though most researchers believe P ≠ NP. In AI this means: expect worst-case exponential behaviour for general search, SAT, planning and inference, and rely on structure, heuristics and approximation.

## A.2 Vectors and matrices as shape contracts

A **vector** x = ⟨x₁, …, xₙ⟩ is an ordered list of numbers; vectors add elementwise and scale by numbers. The **dot product** x·y = ∑ᵢ xᵢyᵢ; the **Euclidean norm** ‖x‖ = √(x·x); the angle between vectors satisfies cos φ = x·y / (‖x‖‖y‖).

A **matrix** A of size m×n has entries aᵢⱼ (row i, column j). Shape contract: an m×n matrix times an n×p matrix gives m×p, with (AB)ᵢⱼ = ∑ₖ aᵢₖbₖⱼ; for x in Rⁿ, Ax is in Rᵐ. Matrix multiplication is associative but **not commutative** (AB ≠ BA in general). The **identity** I has ones on the diagonal (AI = IA = A). The **transpose** Aᵀ swaps rows and columns, with (AB)ᵀ = BᵀAᵀ. A square matrix is **symmetric** if A = Aᵀ.

The **inverse** A⁻¹ of a square matrix satisfies AA⁻¹ = A⁻¹A = I; it exists exactly when the **determinant** det A ≠ 0 (otherwise A is **singular**). For 2×2:

```text
A = [a b; c d],   det A = ad − bc,   A⁻¹ = (1/(ad − bc)) · [d −b; −c a]
```

A **system of linear equations** Ax = b is solved by **Gaussian elimination**: subtract multiples of rows to reach upper-triangular form, then back-substitute; it costs O(n³) for n equations. Solve linear systems directly rather than explicitly constructing an inverse when possible (cheaper and numerically more accurate).

A **covariance matrix** Σᵢⱼ = E[(Xᵢ − μᵢ)(Xⱼ − μⱼ)] is symmetric and positive semidefinite (xᵀΣx ≥ 0 for all x); it is singular when one feature is an exact linear function of others. **Eigenvectors** v of A satisfy Av = λv (companion note: they reappear in principal-component and stationary-distribution calculations).

## A.3 Probability laws and parameters

(The axioms and Bayes’ rule are in Chapter 12; this section summarises distributions.)

- A **probability mass function** (discrete) P(X = x) is between 0 and 1 and sums to 1 over all values. A **probability density function** p(x) (continuous) is ≥ 0 and integrates to 1; P(a ≤ X ≤ b) = ∫ₐᵇ p(x) dx, and P(X = x) = 0 for any single point. A density may exceed 1 at a point (uniform on [0, 0.5] has density 2).
- The **cumulative distribution function** F(x) = P(X ≤ x) is nondecreasing from 0 to 1; for a density, p(x) = dF/dx.
- **Expectation** E[X] = ∑ x P(x) or ∫ x p(x) dx; it is linear: E[aX + bY] = aE[X] + bE[Y]. **Variance** Var(X) = E[(X − E[X])²] = E[X²] − E[X]²; standard deviation σ = √Var. For independent X, Y, Var(X + Y) = Var X + Var Y.
- Key distributions: **Bernoulli**(p); **binomial**(n, p): P(k) = C(n, k)pᵏ(1 − p)ⁿ⁻ᵏ, mean np, variance np(1 − p); **uniform** on [a, b]: density 1/(b − a), mean (a + b)/2, variance (b − a)²/12.
- **Gaussian (normal)** N(μ, σ²):

```text
p(x) = 1/(σ√(2π)) · exp( −(x − μ)² / (2σ²) )
standard normal: μ = 0, σ = 1;  P(|X − μ| < σ) ≈ 0.683,  < 2σ ≈ 0.954,  < 3σ ≈ 0.997
multivariate:  p(x) = (2π)^(−d/2) · |Σ|^(−1/2) · exp( −½ (x − μ)ᵀ Σ⁻¹ (x − μ) )
```

  Its cdf has no closed form; it is written Φ((x − μ)/σ) using the standard normal cdf Φ (computable from the error function).
- **Central limit theorem**: the sum (or mean) of n independent, identically distributed variables with finite mean μ and variance σ² is approximately Gaussian, N(nμ, nσ²), for large n. This is why Gaussian noise models are so common.

E and Var summarise different aspects of a distribution; correlation alone does not determine the joint law. Choose distributions by support (e.g. a duration cannot be negative) and assumptions as well as fit.

## Worked examples

### Example 1: proving a Θ bound

Claim: T(n) = 4n² + 2n ∈ Θ(n²).

```text
Upper: for n ≥ 1, 2n ≤ 2n², so T(n) ≤ 4n² + 2n² = 6n².   k = 6, n₀ = 1 ⇒ T ∈ O(n²)
Lower: for n ≥ 1, T(n) ≥ 4n².                            k = 4, n₀ = 1 ⇒ T ∈ Ω(n²)
```

Hence Θ(n²). T is also in O(n³) (a loose upper bound) but not in Ω(n³): for any k, 4n² + 2n < k·n³ once n is large.

### Example 2: matrix product, inverse, and a linear system

```text
A = [1 2; 3 4],  B = [0 1; 1 0]
AB = [2 1; 4 3]       BA = [3 4; 1 2]          ⇒ AB ≠ BA
det A = 1·4 − 2·3 = −2
A⁻¹ = (1/−2)·[4 −2; −3 1] = [−2 1; 1.5 −0.5]   check: A·A⁻¹ = [1 0; 0 1]
```

Solve 2x + y − z = 8, −3x − y + 2z = −11, −2x + y + 2z = −3 by elimination:

```text
R2 ← R2 + 1.5·R1:   0.5y + 0.5z = 1
R3 ← R3 + R1:         2y +    z = 5
R3 ← R3 − 4·R2:              −z = 1   ⇒ z = −1
back-substitute:  0.5y − 0.5 = 1 ⇒ y = 3;   2x + 3 + 1 = 8 ⇒ x = 2
```

Check in the second equation: −6 − 3 − 2 = −11. ✓

### Example 3: Gaussian and the central limit theorem

The standard normal density at its mean is 1/√(2π) = 0.399. For N(0, 0.25) (σ = 0.5) at x = 1: (1/(0.5√(2π)))·e^(−1/0.5) = 0.798·0.1353 = 0.108.

Sum S of 100 fair dice: one die has mean 3.5 and variance 35/12, so S ≈ N(350, 291.67), σ = 17.08. P(S ≥ 380) ≈ 1 − Φ((379.5 − 350)/17.08) = 1 − Φ(1.727) = 0.042 (the 0.5 is a continuity correction for an integer-valued sum).

## Common mistakes and exam traps

- Reading O as “tight”: O is only an upper bound; use Θ for tight.
- Thinking NP means “not polynomial”: it means *nondeterministic* polynomial; every problem in P is in NP.
- Saying an NP-complete problem is proven to need exponential time: unknown unless P ≠ NP.
- Reducing in the wrong direction: to show B is hard, reduce a known hard problem *to* B.
- Multiplying matrices with mismatched shapes or assuming AB = BA.
- Treating a density value as a probability (it can exceed 1).

## Summary / cheat sheet

- f ∈ O(g): f ≤ k·g eventually; Ω: ≥; Θ: both. Hierarchy 1 ≺ log n ≺ n ≺ n log n ≺ n² ≺ 2ⁿ ≺ n!.
- P ⊆ NP ⊆ PSPACE; NP-complete = in NP and NP-hard; SAT first NP-complete; co-NP, #P.
- (AB)ᵢⱼ = ∑ₖ aᵢₖbₖⱼ; (AB)ᵀ = BᵀAᵀ; 2×2 inverse formula; Gaussian elimination O(n³).
- pmf sums to 1, pdf integrates to 1; E linear; Var = E[X²] − E[X]²; N(μ, σ²) density; 68–95–99.7; CLT.

## Practice problems

**1.** Is 3n log₂ n + 10n ∈ O(n log n)? Give constants.

**Solution.** Yes. For n ≥ 2, log₂ n ≥ 1, so 10n ≤ 10n log₂ n and the sum is ≤ 13 n log₂ n. Take k = 13, n₀ = 2.

**2.** Show that 2ⁿ⁺¹ ∈ O(2ⁿ) but 2²ⁿ ∉ O(2ⁿ).

**Solution.** 2ⁿ⁺¹ = 2·2ⁿ, so k = 2 works. 2²ⁿ / 2ⁿ = 2ⁿ grows without bound, so no constant k satisfies 2²ⁿ ≤ k·2ⁿ for all large n.

**3.** A set S of vertices is independent (no edge inside S) exactly when V \ S is a vertex cover (touches every edge). Use this to explain why Vertex Cover is NP-hard given that Independent Set is.

**Solution.** Map an Independent Set instance (G, k) to the Vertex Cover instance (G, |V| − k). This takes linear time, and G has an independent set of size ≥ k iff it has a vertex cover of size ≤ |V| − k, by the stated fact. So any polynomial algorithm for Vertex Cover would solve Independent Set, hence Vertex Cover is NP-hard (and in NP, so NP-complete).

**4.** For x = ⟨3, 4⟩ and y = ⟨1, 2⟩, find x·y, ‖x‖, ‖y‖ and cos of the angle between them.

**Solution.** x·y = 3 + 8 = 11; ‖x‖ = 5; ‖y‖ = √5 = 2.236; cos φ = 11/(5·2.236) = 0.984 (φ ≈ 10.3°).

**5.** Data points (1, 2), (2, 4), (3, 6), (4, 8). Compute the (population) covariance matrix and explain why it is singular.

**Solution.** Means 2.5 and 5. Var(x) = (2.25 + 0.25 + 0.25 + 2.25)/4 = 1.25; Var(y) = 4·1.25 = 5; Cov = 2·1.25 = 2.5. Σ = [1.25 2.5; 2.5 5], det = 6.25 − 6.25 = 0. Singular because y = 2x exactly: the data lie on a line, so the direction ⟨2, −1⟩ has zero variance.

**6.** A coin with P(heads) = 0.3 is flipped 5 times. Find P(exactly 2 heads), the mean and the variance of the number of heads.

**Solution.** C(5, 2)·0.3²·0.7³ = 10·0.09·0.343 = 0.3087. Mean np = 1.5; variance np(1 − p) = 1.05.

**7.** (Original check.) Can T(n) = 4n² + 2n be O(n³) and Θ(n²) at the same time?

**Solution.** Yes. O(n³) is a loose eventual upper bound; Θ(n²) specifies tight growth up to constants (Example 1).

[Edition and section-order reference: AIMA 4th US edition](https://aima.cs.berkeley.edu/contents.html)
