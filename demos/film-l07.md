# Lesson 7, the film: Coverage and Comply Gate

Runs at tag `L07`. To type it yourself: `git checkout L07` in a fresh clone, then the lines after each `$`.

> So the gate has its own tests: 40 of 40 passes, 39 of 40 fails, an empty report fails, an unknown step fails. (`full_coverage_passes`, `one_missed_line_fails`, `an_empty_report_fails`)

```console
$ grep -oE '\w+_\w+\(\)' tests/gate.rs
full_coverage_passes()
one_missed_line_fails()
an_empty_report_fails()
an_unknown_step_is_a_usage_error()
```

> An untested gate could pass anything. This one has its own tests. (`usage`, `exit=2`)

```console
$ sh scripts/coverage-gate.sh nonsense; echo "exit=$?"
usage: coverage-gate.sh [comply|coverage|all]
exit=2
```
