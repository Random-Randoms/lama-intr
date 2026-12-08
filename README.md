# Lama language stack interpreter

## Installation

1. Install `rust` and `make`
2. Build
```shell
cargo build --release
```
3. Cargo usually places binary in `target/release/`.

`lama-intr` requires `x86_64` architecture with `linux` os

## Testing

### Interpreter

If you have `dos2unix` and `lamac` 1.3 installed, you can verify bytecode interpreter against
`lamac` stack machine code interpreter (`lamac -s`):

```shell
# build debug version
cargo build 

cd test

# base version
bash test.sh

# verified version
bash test.sh --verified
```

### Analyzer
If you have `lamac` 1.3 installed, ou can analyze `Sort.lama` file from Lama preformance suite with the following command:
```shell
lamac -b Lama/perfomance/Sort.lama
cargo run --release -- --file Sort.bc --analyze
```

## Usage

### Interpretation
Interpret Lama bytecode (`*.bc` files) with following command
```shell
cargo run --release --  --file foo.bc
```

### Analysis
```shell
cargo run --release -- --file boo.bc --analyze
```
This command will print

### Verification
Verify program:
```shell
cargo run --release -- --file boo.bc --verify
```
Verify program and run it (with verification info and redundant checks disabled):
```shell
cargo run --release -- --file boo.gc --verified
```

## Performance
This interpreter is around as fast as `lamac -s` implementation (both base and verified versions).
Verification took insignificatn amount of time, compared to execution.
Measured for `Sort.lama` file from Lama performance suite.
```shell
$ cd perf
$ bash perf.sh
lamac -i

real    17m12.580s
user    16m54.154s
sys     0m19.381s
lamac -s

real    5m10.655s
user    4m54.290s
sys     0m15.723s
base version

real    5m2.048s
user    4m0.071s
sys     1m0.285s
verification

real    0m0.005s
user    0m0.003s
sys     0m0.000s
verified version

real    4m48.614s
user    4m11.964s
sys     0m37.013s
```

## Notes

This implementation uses patched version of lama runtime.
