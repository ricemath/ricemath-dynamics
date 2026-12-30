# Language coverage

Each language folder has the functions of the C header. A function that a language does not have is in one of two lists. The file `tools/language_gaps.txt` lists the functions that are not written yet. This table lists the functions that a language cannot have, or that it has under another name, with the reason. The check `tools/check_language_functions.py` runs in the gate and refuses a function that is in neither list.

| language | function | reason |
| --- | --- | --- |
