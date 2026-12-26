# Rust migration plan: watch-zepp (TypeScript/JavaScript)

1 package, 4 source files (757 lines), 0 test files, 0 UI files, grouped into 4 units.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 3 | 1 | 0 | 0 |

## Start here

No unit exports anything a bridge can carry yet: the units below expose constants, types or nothing a port could call.

## Order by package

Packages come after the workspace packages they use. Inside a package, port by wave: a unit's imports are in earlier waves.

### 1. amazfit-balance2-nav (`.`, node, 0 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `app.js` | ready | 12 | 96 | napi-rs | - |
| 0 | `scripts/` | ready | 15 | 96 | napi-rs | Insertion-ordered maps and object keys (2); JSON round-trips (1) |
| 0 | `app-side/` | ready | 107 | 74 | napi-rs | String offsets and slicing (1); State outside the arguments (globals, environment) (13) |
| 0 | `page/` | caution | 623 | 47 | napi-rs | String offsets and slicing (1); State outside the arguments (globals, environment) (2) |

## npm dependencies

| Package | Units | Rust | Fit | Note |
| --- | ---: | --- | --- | --- |
| `@zeppos/zml` | 3 | ? | unknown |  |
| `@zos/device` | 1 | ? | unknown |  |
| `@zos/display` | 1 | ? | unknown |  |
| `@zos/fs` | 1 | ? | unknown |  |
| `@zos/sensor` | 1 | ? | unknown |  |
| `@zos/ui` | 1 | ? | unknown |  |

## Risk guide

- **String offsets and slicing** (High): Rust slices strings at UTF-8 byte offsets that fall on character boundaries. Convert offsets from the source's indexing units as needed and test with non-ASCII text.
- **Insertion-ordered maps and object keys** (Medium): JS Map, Set and object keys keep insertion order. `HashMap` does not: use `indexmap` wherever order reaches output. With serde_json's `preserve_order`, `Map::remove` swaps the last key into the hole: use `shift_remove` for JS `delete`. Sort with `js::sort` when a comparator can return NaN: the order then depends on V8's algorithm.
- **Exceptions** (Low): Represent source exceptions with `Result`. Preserve the original exception type and message when errors cross the bridge.
- **Async and promises** (Medium): Promises become futures. Bridge with napi-rs `async fn` or `wasm-bindgen-futures`, or keep the async shell in JS and port the sync core.
- **Number semantics** (Low): JS numbers are f64; bitwise ops truncate to i32; parseInt is lenient. Pick Rust integer types deliberately. Printing differs: `${n}` gives `1e+21`, `1e-7` and `0` for -0 where Rust's `{}` does not, so use `js::number_to_string`. `Math.round` rounds halves up (-2.5 gives -2), Rust's `round` away from zero: use `js::math_round`. `toFixed` rounds exact halves up ((2.5).toFixed(0) is "3"), Rust's `{:.0}` to even.
- **JSON round-trips** (Low): JSON.stringify key order and number formatting must match `serde_json` output if the result is user-visible.
- **Clock and random numbers** (Low): Results that depend on the time or on random numbers differ on every run, so a plain recording cannot pin them down. Record with `record --pin-clock` (TS/JS with the napi bridge, Python): `Date.now()`, `new Date()` and `Math.random` (`time.time`, `datetime.now` and `random`) then return fixed values during record, diff and gate, and the port reads the same ones from `src/port/pinned.rs` (`now_ms()`, `random()`, a documented mulberry32). Or pass the time and the seed in as parameters.
- **State outside the arguments (globals, environment)** (Medium): A function that reads or changes a module, package or global variable, or reads the environment, does not depend on its arguments alone: a port owns a second copy of the variable (other code of the source module no longer sees its changes) and a recording holds this machine's value. `bridge` keeps such an export in the source language; port it together with the state, or pass the state in as a parameter.

## Whole app

Shape: **library**.

| Entry point | Kind | Found from |
| --- | --- | --- |
| amazfit-balance2-nav: `.` | library | no main and no server: the package's public API |

### Every dependency

| Dependency | Declared | Used by | Rust | Fit | Note |
| --- | --- | --- | --- | --- | --- |
| `@zeppos/zml` | yes | 3 | ? | unknown |  |
| `@zos/device` | no | 1 | ? | unknown |  |
| `@zos/display` | no | 1 | ? | unknown |  |
| `@zos/fs` | no | 1 | ? | unknown |  |
| `@zos/sensor` | no | 1 | ? | unknown |  |
| `@zos/ui` | no | 1 | ? | unknown |  |

### Pieces, in port order

- wave 0: `app-side/` (107 lines)
- wave 0: `app.js` (12 lines)
- wave 0: `page/` (623 lines)
- wave 0: `scripts/` (15 lines)

### Decisions for the user

**D1** (shape): The app is a library, entered through amazfit-balance2-nav (.). Port every entry point, in that shape?

> Yes: the Rust crate's public API becomes the library's front door

**D2** (dependency @zeppos/zml): Which crate replaces @zeppos/zml (used by 3 units)?

> Research it against primary sources into rust/research/@zeppos-zml.md before porting what uses it

**D3** (dependency @zos/device): Which crate replaces @zos/device (used by 1 unit)?

> Research it against primary sources into rust/research/@zos-device.md before porting what uses it

**D4** (dependency @zos/display): Which crate replaces @zos/display (used by 1 unit)?

> Research it against primary sources into rust/research/@zos-display.md before porting what uses it

**D5** (dependency @zos/fs): Which crate replaces @zos/fs (used by 1 unit)?

> Research it against primary sources into rust/research/@zos-fs.md before porting what uses it

**D6** (dependency @zos/sensor): Which crate replaces @zos/sensor (used by 1 unit)?

> Research it against primary sources into rust/research/@zos-sensor.md before porting what uses it

**D7** (dependency @zos/ui): Which crate replaces @zos/ui (used by 1 unit)?

> Research it against primary sources into rust/research/@zos-ui.md before porting what uses it

