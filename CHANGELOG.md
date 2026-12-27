# Changelog

## 0.2.0

- Reusing a task id replaces the task instead of leaking its load.
- Large weights and capacities no longer overflow.
- Registering a known node keeps the load of its tasks.
- `set_status(Offline)` takes the node's tasks off it and returns their ids.
- Equal loads are broken by node id.
- Licence is MIT; repository field corrected.
