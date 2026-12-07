# Artificial Intelligence: A Modern Approach

An independent study companion to Stuart Russell and Peter Norvig, *Artificial Intelligence: A Modern Approach*, fourth US edition, Pearson (2020), ISBN 978-0-13-461099-3. The [official US contents](https://aima.cs.berkeley.edu/contents.html) set the order; the explanations, worked checks and code are original. The fourth Global edition numbers some chapters differently.

## Read the notes

From the repository root, run `python3 -m http.server 8000` and open [the local reader](http://localhost:8000). The chapter index, within-chapter navigation and full-text search work from the same Markdown files. Markdown and code previews require the reader's pinned CDN scripts; the source files can also be read directly here. The notes aim to explain what problem a technique solves, what assumptions it needs, and when a simpler approach is better.

## Run the paired labs

[The invented museum-floor exercise](labs.md) focuses on A* and a lower-bound heuristic. The search implementations compare routes against Bellman–Ford on all 19,683 boards. The [hidden-state filter](chapters/14.md) checks 511 sensor histories against exact path enumeration. Neither lab has external dependencies.

```sh
python3 examples/astar.py
rustc --edition=2021 -D warnings examples/astar.rs -o /tmp/aima-astar
/tmp/aima-astar
python3 examples/filter.py
rustc --edition=2021 -D warnings examples/filter.rs -o /tmp/aima-filter
/tmp/aima-filter
```

## Chapter index

### Part I: Artificial Intelligence

- [01 · Introduction](chapters/01.md)
- [02 · Intelligent Agents](chapters/02.md)

### Part II: Problem-solving

- [03 · Solving Problems by Searching](chapters/03.md)
- [04 · Search in Complex Environments](chapters/04.md)
- [05 · Adversarial Search and Games](chapters/05.md)
- [06 · Constraint Satisfaction Problems](chapters/06.md)

### Part III: Knowledge, reasoning, and planning

- [07 · Logical Agents](chapters/07.md)
- [08 · First-Order Logic](chapters/08.md)
- [09 · Inference in First-Order Logic](chapters/09.md)
- [10 · Knowledge Representation](chapters/10.md)
- [11 · Automated Planning](chapters/11.md)

### Part IV: Uncertain knowledge and reasoning

- [12 · Quantifying Uncertainty](chapters/12.md)
- [13 · Probabilistic Reasoning](chapters/13.md)
- [14 · Probabilistic Reasoning over Time](chapters/14.md)
- [15 · Probabilistic Programming](chapters/15.md)
- [16 · Making Simple Decisions](chapters/16.md)
- [17 · Making Complex Decisions](chapters/17.md)
- [18 · Multiagent Decision Making](chapters/18.md)

### Part V: Machine Learning

- [19 · Learning from Examples](chapters/19.md)
- [20 · Learning Probabilistic Models](chapters/20.md)
- [21 · Deep Learning](chapters/21.md)
- [22 · Reinforcement Learning](chapters/22.md)

### Part VI: Communicating, perceiving, and acting

- [23 · Natural Language Processing](chapters/23.md)
- [24 · Deep Learning for Natural Language Processing](chapters/24.md)
- [25 · Computer Vision](chapters/25.md)
- [26 · Robotics](chapters/26.md)

### Part VII: Conclusions

- [27 · Philosophy, Ethics, and Safety of AI](chapters/27.md)
- [28 · The Future of AI](chapters/28.md)

### Appendices

- [A · Mathematical Background](chapters/a.md)
- [B · Notes on Languages and Algorithms](chapters/b.md)

## Attribution

This companion is not affiliated with the authors or publisher. The [MIT license](LICENSE) covers this repository's original material, not the textbook, its illustrations, exercises or authors' code.
