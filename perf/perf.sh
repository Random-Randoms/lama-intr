time lamac -s ../Lama/performance/Sort.lama </dev/null
lamac -b ../Lama/performance/Sort.lama
time ../target/release/lama-intr --file Sort.bc
