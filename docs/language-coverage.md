# Language coverage

Each language folder has the functions of the C header. A function that a language does not have is in one of two lists. The folder `tools/language_gaps/` has one file for each language, `LANGUAGE.txt`, that lists the functions that are not written yet. This table lists the functions that a language cannot have, or that it has under another name, with the reason. The check `tools/check_language_functions.py` runs in the gate and refuses a function that is in neither list.

| language | function | reason |
| --- | --- | --- |
| excel | sdof_new | Each worksheet function takes omega and zeta directly; no system record is passed between cells. The uncertain forms take their standard deviations and correlation directly as well. |
| excel | sdof_new_propagate | Each worksheet function takes omega and zeta directly; no system record is passed between cells. The uncertain forms take their standard deviations and correlation directly as well. |
| excel | sdof_new_u | Each worksheet function takes omega and zeta directly; no system record is passed between cells. The uncertain forms take their standard deviations and correlation directly as well. |
| excel-xll | sdof_new | Each worksheet function takes omega and zeta directly; no system record is passed between cells. The uncertain forms take their standard deviations and correlation directly as well. |
| excel-xll | sdof_new_propagate | Each worksheet function takes omega and zeta directly; no system record is passed between cells. The uncertain forms take their standard deviations and correlation directly as well. |
| excel-xll | sdof_new_u | Each worksheet function takes omega and zeta directly; no system record is passed between cells. The uncertain forms take their standard deviations and correlation directly as well. |
