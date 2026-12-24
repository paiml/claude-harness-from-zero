# Lesson 7: Coverage and Comply Gate

Runs at tag `L07`. To type it yourself: `git checkout L07` in a fresh clone, then the lines after each `$`.

> Lesson 7 adds one command, make gate. First, it runs make check. Only then does it run the gate script. (`gate: check`, `sh scripts/coverage-gate.sh`)

```console
$ grep -A 1 '^gate:' Makefile
gate: check
	sh scripts/coverage-gate.sh
```

> The gate has its own tests. 40 of 40 passes. 39 of 40 fails. An empty report fails. An unknown step fails. (`full_coverage_passes`, `one_missed_line_fails`, `an_empty_report_fails`, `an_unknown_step_is_a_usage_error`)

```console
$ grep -nE '^fn (an|full|one)' tests/gate.rs
24:fn full_coverage_passes() {
31:fn one_missed_line_fails() {
38:fn an_empty_report_fails() {
45:fn an_unknown_step_is_a_usage_error() {
```

> One missed line fails the gate. It prints lines covered out of the total. (`39 of 40 lines covered`, `exit=1`)

```console
$ echo 'COVERAGE_GENERATE=0 COVERAGE_JSON=cov.json sh scripts/coverage-gate.sh coverage' > gate.sh
$ echo '{"lines":{"count":40,"covered":39}}' > cov.json
$ sh gate.sh 2> why.txt; echo "exit=$?"
exit=1
$ head -n 1 why.txt
coverage gate: 39 of 40 lines covered, 100 percent is required
```

> Every line covered. The gate passes. (`40 of 40 lines covered (100 percent)`, `exit=0`)

```console
$ echo '{"lines":{"count":40,"covered":40}}' > cov.json
$ sh gate.sh; echo "exit=$?"
coverage gate: 40 of 40 lines covered (100 percent)
exit=0
```
