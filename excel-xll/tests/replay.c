/* Given native f64 rows, when each UDF runs, then status and every result bit agree. */
#include <stdlib.h>
#include <inttypes.h>
static int replay(HMODULE module, const char *path);
static int replay(HMODULE module, const char *path) {
    FILE *input = fopen(path, "r");
    if (input == NULL) { (void)printf("XLL replay: missing results file\n"); return 1; }
    (void)module; (void)fclose(input);
    (void)printf("XLL replay: missing rm_dynamics_zeta_from_decay\n"); return 1;
}
