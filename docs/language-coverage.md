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
| matlab | modes_work_len | The MEX gateway allocates the mode solver's work buffers automatically; callers do not supply scratch memory. |
| perl | sdof_new | A system is a hash reference with omega and zeta; consuming functions validate these fields, so there is no separate constructor. |
| perl | sdof_new_propagate | An uncertain system is a hash reference whose omega and zeta fields hold value and std_dev records; consuming functions propagate their uncertainty, so there is no separate system constructor. |
| perl | sdof_new_u | An uncertain system is a hash reference whose omega and zeta fields hold value and std_dev records; consuming functions accept these records directly, so there is no separate system constructor. |
