step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_c_forms.py --check
python3 -I tools/gen_python_forms.py --check
python3 -I tools/gen_wasm_forms.py --check
if [ -f target/wasm32-unknown-unknown/release/ricemath_hep_spectral_wasm.wasm ]; then
  HEP_SPECTRAL_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_hep_spectral_wasm.wasm" node wasm/js/test/forms.mjs
fi
