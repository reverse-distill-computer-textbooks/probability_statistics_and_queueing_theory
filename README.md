# Probability, Statistics, and Queueing Theory

Original companion to Arnold O. Allen’s *Probability, Statistics, and Queueing Theory: With Computer Science Applications*, [Academic Press first edition, 1978](https://www.sciencedirect.com/book/9780120510504/probability-statistics-and-queueing-theory), ISBN 978-0-12-051050-4. Eight chapters, 39 numbered sections, back-matter orientation, and paired Python and Rust examples.

- [Start here](start.md) to run the labs and see how the first edition was verified.
- [Chapter index](CHAPTERS.md) for the independent Markdown notes.
- Intended Pages URL: [textbook reader](https://reverse-distill-computer-textbooks.github.io/probability_statistics_and_queueing_theory/). The private commit does not deploy it publicly. The local reader uses pinned CDN dependencies for Markdown rendering, sanitization, and syntax highlighting.

## Run locally

```sh
python3 -m http.server 8000
# Open http://localhost:8000/ in your browser.
```

```sh
python3 -m unittest discover -s tests -v
for lab in finite_source exposure; do
  python3 "examples/$lab.py"
  rustc --edition=2021 "examples/$lab.rs" -o "/tmp/$lab"
  "/tmp/$lab"
  rustc --edition=2021 --test "examples/$lab.rs" -o "/tmp/test-$lab"
  "/tmp/test-$lab"
done
```

The examples are standard-library only. The license covers the original companion, not the source book.
