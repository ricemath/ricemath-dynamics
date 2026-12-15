Plan: port src/pulse.rs and src/spectrum.rs to Ada child packages Pulse and Spectrum, with replay tests.
Done: Pulse (5 functions), Spectrum (Response_Spectrum, Response_Spectrum_Total), tests in pulse_spectrum_tests.adb.
Blocked: the three ductility functions need Newmark_Bilinear, which is not in the Ada crate yet.
Next: build the tests with gprbuild, fix errors, run, commit.
