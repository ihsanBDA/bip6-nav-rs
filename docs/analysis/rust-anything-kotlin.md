# Rust migration plan: android-companion (Kotlin)

2 packages, 8 source files (3155 lines), 0 test files, 0 UI files, grouped into 1 unit.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 0 | 0 | 1 | 0 |

## Start here

No unit is a safe first port yet. See the blocked units and dependencies below.

## Order by package

Packages come after the workspace packages they use. Inside a package, port by wave: a unit's imports are in earlier waves.

### 1. app (`app`, portable, 0 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `app/src/main/java/id/amazfit/navcompanion/` | blocked | 3155 | 0 | JNI | String offsets and slicing (14); Null references (56) |

## Maven dependencies

| Package | Units | Rust | Fit | Note |
| --- | ---: | --- | --- | --- |
| `android.Manifest` | 1 | - | none | The Android framework is the platform the port runs under, not a library it replaces. |
| `android.annotation` | 1 | - | none | The Android framework is the platform the port runs under, not a library it replaces. |
| `android.app` | 1 | - | none | The Android framework is the platform the port runs under, not a library it replaces. |
| `android.content` | 1 | - | none | The Android framework is the platform the port runs under, not a library it replaces. |
| `android.graphics` | 1 | - | none | The Android framework is the platform the port runs under, not a library it replaces. |
| `android.location` | 1 | - | none | The Android framework is the platform the port runs under, not a library it replaces. |
| `android.os` | 1 | - | none | The Android framework is the platform the port runs under, not a library it replaces. |
| `android.speech` | 1 | - | none | The Android framework is the platform the port runs under, not a library it replaces. |
| `android.text` | 1 | - | none | The Android framework is the platform the port runs under, not a library it replaces. |
| `android.util` | 1 | - | none | The Android framework is the platform the port runs under, not a library it replaces. |
| `android.view` | 1 | - | none | The Android framework is the platform the port runs under, not a library it replaces. |
| `android.widget` | 1 | - | none | The Android framework is the platform the port runs under, not a library it replaces. |
| `androidx.appcompat` | 1 | - | none | The Android framework is the platform the port runs under, not a library it replaces. |
| `androidx.core` | 1 | - | none | The Android framework is the platform the port runs under, not a library it replaces. |
| `com.huawei` | 1 | ? | unknown |  |
| `org.osmdroid` | 1 | ? | unknown |  |
| `org.json` | 1 | serde_json | good |  |

## Blocked

- `app/src/main/java/id/amazfit/navcompanion/`: `android.Manifest` has no Rust equivalent.

## Risk guide

- **String offsets and slicing** (High): Rust slices strings at UTF-8 byte offsets that fall on character boundaries. Convert offsets from the source's indexing units as needed and test with non-ASCII text.
- **Dynamic typing** (Medium): Values whose shape is checked at runtime need an explicit Rust enum or `serde_json::Value`.
- **Exceptions** (Low): Represent source exceptions with `Result`. Preserve the original exception type and message when errors cross the bridge.
- **Class inheritance** (Medium): Class hierarchies become traits plus composition; `instanceof` checks become enums.
- **Reflection and prototypes** (Medium): Proxy, Reflect, Symbol and prototype tricks need a redesign, not a translation.
- **Callback-shaped APIs** (Medium): Function-typed parameters and methods cross the bridge on every call. Keep boundaries coarse: pass data in, get data out.
- **Integer width and overflow** (Medium): Python ints never overflow; C, Go and Java ints wrap or are undefined on overflow. Pick i64, i128 or a bignum crate deliberately, and use wrapping_* where the source wraps.
- **Division and modulo** (Medium): Kotlin integer `/` and `%` truncate toward zero and the remainder takes the sign of the dividend, like Rust: do not add a floor correction or switch to `div_euclid`, each changes some results when an operand is negative. An integer zero divisor throws ArithmeticException: return `Err`, since `wrapping_div` panics on it too. `MIN_VALUE / -1` wraps to `MIN_VALUE` and `MIN_VALUE % -1` is 0, where Rust panics: use `wrapping_div` and `wrapping_rem` at the source's width (`i32` for an int, short or byte, since Java and Kotlin divide those as int, and `i64` for a long). Float division by zero gives an infinity or NaN, as in Rust.
- **Concurrency** (Medium): Threads, goroutines and locks need a design in Rust (channels, Send/Sync), not a line-by-line translation; keep concurrency in the caller where possible.
- **Null references** (Medium): Any reference may be null in the source: decide per parameter whether it is `Option` and what null means, instead of mapping every value to `Option`.
- **Clock and random numbers** (Low): Results that depend on the time or on random numbers differ on every run, so a recording cannot pin them down, and `record` cannot fix the clock or the seed of a Kotlin original. `bridge` keeps a function that takes nothing and reads the clock or randomness in Kotlin, since its one recorded case is one moment. For the others, pass the time and the seed in as parameters, so the same arguments give the same result in the original and in the port.
- **State outside the arguments (globals, environment)** (Medium): A function that reads or changes a module, package or global variable, or reads the environment, does not depend on its arguments alone: a port owns a second copy of the variable (other code of the source module no longer sees its changes) and a recording holds this machine's value. `bridge` keeps such an export in the source language; port it together with the state, or pass the state in as a parameter.
- **Global and app state** (Medium): The result depends on state the running app owns: a singleton reached through a static accessor (`LocaleManager.instance()`, `getInstance()`) or a static field that changes. A port has no such state to read, so `bridge` keeps a function that reads it, directly or through the unit's other functions, in the original. Port the pure part with that state as parameters (the locale, the visitor id) and leave the read in the caller.

## Whole app

Shape: **library**.

| Entry point | Kind | Found from |
| --- | --- | --- |
| app: `app` | library | no main and no server: the package's public API |

### Every dependency

| Dependency | Declared | Used by | Rust | Fit | Note |
| --- | --- | --- | --- | --- | --- |
| `androidx.appcompat:appcompat` (also `android.Manifest`, `android.annotation`, `android.app`, `android.content`, `android.graphics`, `android.location`, `android.os`, `android.speech`, `android.text`, `android.util`, `android.view`, `android.widget`, `androidx.appcompat`, `androidx.core`, `androidx.core:core-ktx`) | yes | 1 | - | none | The Android framework is the platform the port runs under, not a library it replaces. |
| `com.huawei` | no | 1 | ? | unknown |  |
| `org.osmdroid` | no | 1 | ? | unknown |  |
| `com.google.android.material:material` | yes | 0 | ? | unknown |  |
| `com.huawei.hms:wearengine` | yes | 0 | ? | unknown |  |
| `org.osmdroid:osmdroid-android` | yes | 0 | ? | unknown |  |
| `org.json` | no | 1 | serde_json | good |  |

### Pieces, in port order

- wave 0: `app/src/main/java/id/amazfit/navcompanion/` (3155 lines)

### Decisions for the user

**D1** (shape): The app is a library, entered through app (app). Port every entry point, in that shape?

> Yes: the Rust crate's public API becomes the library's front door

**D2** (blocked app/src/main/java/id/amazfit/navcompanion/): app/src/main/java/id/amazfit/navcompanion/ is blocked: `android.Manifest` has no Rust equivalent. Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D3** (dependency androidx.appcompat:appcompat): No crate does what androidx.appcompat:appcompat does (used by 1 unit; The Android framework is the platform the port runs under, not a library it replaces). Reimplement what the app uses, or drop the feature?

> Reimplement only the part the app uses, proved by its recorded cases

**D4** (dependency com.huawei): Which crate replaces com.huawei (used by 1 unit)?

> Research it against primary sources into rust/research/com.huawei.md before porting what uses it

**D5** (dependency org.osmdroid): Which crate replaces org.osmdroid (used by 1 unit)?

> Research it against primary sources into rust/research/org.osmdroid.md before porting what uses it

**D6** (dependency com.google.android.material:material): Which crate replaces com.google.android.material:material (declared, no unit imports it)?

> Research it against primary sources into rust/research/com.google.android.material-material.md before porting what uses it

**D7** (dependency com.huawei.hms:wearengine): Which crate replaces com.huawei.hms:wearengine (declared, no unit imports it)?

> Research it against primary sources into rust/research/com.huawei.hms-wearengine.md before porting what uses it

**D8** (dependency org.osmdroid:osmdroid-android): Which crate replaces org.osmdroid:osmdroid-android (declared, no unit imports it)?

> Research it against primary sources into rust/research/org.osmdroid-osmdroid-android.md before porting what uses it

