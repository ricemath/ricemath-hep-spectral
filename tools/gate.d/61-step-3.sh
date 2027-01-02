# Blood runs only in a new work copy, with a bounded address space.
have blood
have node
node --test tools/blood_gate_test.mjs blood/math_sources_test.mjs
python3 -I tools/check_blood.py
python3 -I tools/check_blood.py --names
python3 -I tools/check_blood.py --prepare
python3 -I tools/check_blood.py --page
cargo run --offline --locked --quiet --example blood_table > target/blood/table.tsv
blood_run() {
    (cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood "$@")
}
blood_run check
BLOOD_TEST_OUTPUT=$(blood_run test 2>&1) || { printf '%s\n' "$BLOOD_TEST_OUTPUT"; exit 1; }
printf '%s\n' "$BLOOD_TEST_OUTPUT"
printf '%s\n' "$BLOOD_TEST_OUTPUT" | python3 -I tools/check_blood.py --counts
blood_run lint
blood_run build check.main -o ../replay
BLOOD_REPLAY=$(target/blood/replay "$PWD/target/blood/table.tsv" 2>&1) || { printf '%s\n' "$BLOOD_REPLAY"; exit 1; }
printf '%s\n' "$BLOOD_REPLAY"
printf '%s\n' "$BLOOD_REPLAY" | python3 -I tools/check_blood.py --replay
python3 -I tools/check_blood.py --variants
blood_run build example.main -o ../example_bin
target/blood/example_bin > target/blood/example_actual.txt
diff -u target/blood/page-expected.txt target/blood/example_actual.txt
for fault in target/blood/{missing,duplicate,bit}.tsv target/blood/fault-*.tsv; do
    if BLOOD_FAULT=$(target/blood/replay "$PWD/$fault" 2>&1); then
        echo "Blood: replay accepted $fault corruption"; exit 1
    fi
    printf '%s\n' "$BLOOD_FAULT"
    case "${BLOOD_FAULT##*$'\n'}" in
        'ERROR: the Blood functions and the table'*) ;;
        *) echo "Blood: replay gave the wrong final error for $fault"; exit 1 ;;
    esac
done
