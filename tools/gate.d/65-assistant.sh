step "Assistant descriptions: an entry, a true example and a found question for each function"
export RICEMATH_DYNAMICS_BACKEND=ctypes PYTHONPATH=python RICEMATH_DYNAMICS_LIB="$PWD/target/release/libricemath_dynamics_capi.so"
python3 tools/check_assistant.py pyrmathdynamics --self-test
python3 tools/check_assistant.py pyrmathdynamics
