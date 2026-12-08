echo 'lamac -i'
time lamac -i ../Lama/performance/Sort.lama </dev/null
echo 'lamac -s'
time lamac -s ../Lama/performance/Sort.lama </dev/null
echo 'base version'
lamac -b ../Lama/performance/Sort.lama
time ../target/release/lama-intr --file Sort.bc
echo 'verification'
time ../target/release/lama-intr --file Sort.bc --verify
echo 'verified version'
time ../target/release/lama-intr --file Sort.bc --verified
