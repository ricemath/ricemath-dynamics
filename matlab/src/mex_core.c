/* MEX gateway of ricemath.dynamics over the C library. The generated table binds the functions. */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "mex.h"


#define RMX_MAX_SLOTS 8U
#define RMX_MAX_OUT 8U
#define RMX_ID_ARG "ricemath:dynamics:invalid_argument"
#define RMX_U32_MAX 4294967295.0

static double rmx_scalar(const mxArray *a)
{
    if (a == NULL || !(mxIsDouble(a) || mxIsSingle(a)) || mxIsComplex(a) ||
        mxIsSparse(a) || mxGetNumberOfElements(a) != 1U) {
        mexErrMsgIdAndTxt(RMX_ID_ARG, "expected a real scalar");
        return 0.0;
    }
    return mxGetScalar(a);
}
static size_t rmx_size(const mxArray *a)
{
    const double value = rmx_scalar(a);
    if (!(value >= 0.0 && value <= 9007199254740991.0 &&
          value < (double)(SIZE_MAX / sizeof(double)) && (double)(size_t)value == value)) {
        mexErrMsgIdAndTxt(RMX_ID_ARG, "invalid buffer count");
        return 0U;
    }
    return (size_t)value;
}
static size_t rmx_product(size_t a, size_t b)
{
    if (b != 0U && a > (SIZE_MAX / sizeof(double) - 1U) / b) {
        mexErrMsgIdAndTxt(RMX_ID_ARG, "buffer size overflow");
        return 0U;
    }
    return a * b;
}
static void *rmx_vector(const mxArray *a, size_t length, int single)
{
    if (!(mxIsDouble(a) || mxIsSingle(a)) || mxIsComplex(a) || mxIsSparse(a) ||
        mxGetNumberOfDimensions(a) != 2U ||
        (mxGetM(a) > 1U && mxGetN(a) > 1U) || mxGetNumberOfElements(a) != length) {
        mexErrMsgIdAndTxt(RMX_ID_ARG, "expected a real vector of the required length");
        return NULL;
    }
    void *buffer = mxCalloc(length + 1U, single ? sizeof(float) : sizeof(double));
    for (size_t i = 0; i < length; i++) {
        const double v = mxIsSingle(a) ? (double)((const float *)mxGetData(a))[i] : mxGetPr(a)[i];
        if (single) {
            ((float *)buffer)[i] = (float)v;
        } else {
            ((double *)buffer)[i] = v;
        }
    }
    return buffer;
}
#include "ricemath_dynamics_mex_table.h"
#include "ricemath_dynamics_mex_unc.h"
typedef struct rmx_args {
    const mxArray *slot[RMX_MAX_SLOTS];
    size_t n_slots;
    const mxArray *shape;
    int single;
} rmx_args;

static const rmx_entry *rmx_find(const char *name)
{
    for (size_t i = 0; i < RMX_COUNT; i++) {
        if (strcmp(rmx_table[i].name, name) == 0) {
            return &rmx_table[i];
        }
    }
    return NULL;
}

/* Shortest %.17g text that reads back as the same value. */
static void rmx_number(char *buf, size_t size, double v)
{
    for (int digits = 1; digits <= 17; digits++) {
        (void)snprintf(buf, size, "%.*g", digits, v);
        if (strtod(buf, NULL) == v) {
            return;
        }
    }
}

static void rmx_message(char *msg, size_t size, int32_t code, const rm_dynamics_error_detail *d)
{
    char num[40];
    switch (code & 255) {
    case 1:
        (void)snprintf(msg, size, "invalid input %.31s: %.127s", d->field, d->reason);
        break;
    case 2:
        rmx_number(num, sizeof num, d->expected_value);
        (void)snprintf(msg, size, "unstable: dt must be less than %s", num);
        break;
    case 3:
        (void)snprintf(msg, size, "mass matrix not positive definite at column %llu",
                       (unsigned long long)d->index);
        break;
    case 4:
        (void)snprintf(msg, size, "no convergence after %llu sweeps", (unsigned long long)d->found);
        break;
    default:
        (void)snprintf(msg, size, "%s", rm_dynamics_error_kind_name(code));
        break;
    }
}

static void rmx_set_number(mxArray *s, const char *name, double v)
{
    (void)mxAddField(s, name);
    mxSetField(s, 0, name, mxCreateDoubleScalar(v));
}

static void rmx_set_text(mxArray *s, const char *name, const char *text)
{
    (void)mxAddField(s, name);
    mxSetField(s, 0, name, mxCreateString(text));
}

static mxArray *rmx_error_struct(int32_t code, const char *kind, const char *msg,
                                 const rm_dynamics_error_detail *d)
{
    mxArray *s = mxCreateStructMatrix(1, 1, 0, NULL);
    rmx_set_number(s, "status", (double)code);
    rmx_set_text(s, "kind_name", kind);
    rmx_set_text(s, "message", msg);
    if (d->field[0] != '\0') {
        rmx_set_text(s, "field", d->field);
    }
    if (d->reason[0] != '\0') {
        rmx_set_text(s, "reason", d->reason);
    }
    if ((d->set & 1U) != 0U) {
        rmx_set_number(s, "expected", (double)d->expected);
    }
    if ((d->set & 2U) != 0U) {
        rmx_set_number(s, "found", (double)d->found);
    }
    if ((d->set & 4U) != 0U) {
        rmx_set_number(s, "index", (double)d->index);
    }
    if ((d->set & 8U) != 0U) {
        rmx_set_number(s, "expected_value", d->expected_value);
    }
    if ((d->set & 16U) != 0U) {
        rmx_set_number(s, "found_value", d->found_value);
    }
    return s;
}

/* With a second output the failure is returned as a struct; without it the call throws. */
static void rmx_status_error(int32_t code, const rm_dynamics_error_detail *detail,
                             mxArray *plhs[], int nlhs)
{
    char id[96];
    char msg[256];
    const char *kind = rm_dynamics_error_kind_name(code);
    rmx_message(msg, sizeof msg, code, detail);
    if (nlhs >= 2) {
        plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
        plhs[1] = rmx_error_struct(code, kind, msg, detail);
        return;
    }
    (void)snprintf(id, sizeof id, "ricemath:dynamics:%s", kind);
    mexErrMsgIdAndTxt(id, "%s", msg);
}

static int rmx_numeric(const mxArray *a)
{
    return (mxIsDouble(a) || mxIsSingle(a)) && !mxIsComplex(a) && !mxIsSparse(a);
}

static int rmx_same_dims(const mxArray *a, const mxArray *b)
{
    const mwSize nd = mxGetNumberOfDimensions(a);
    if (nd != mxGetNumberOfDimensions(b)) {
        return 0;
    }
    const mwSize *da = mxGetDimensions(a);
    const mwSize *db = mxGetDimensions(b);
    for (mwSize i = 0; i < nd; i++) {
        if (da[i] != db[i]) {
            return 0;
        }
    }
    return 1;
}

/* Adds one slot; the first array that is not a scalar fixes the shape (broadcast). */
static int rmx_add_slot(rmx_args *args, const mxArray *a)
{
    if (a == NULL || !rmx_numeric(a) || args->n_slots >= RMX_MAX_SLOTS) {
        return 0;
    }
    if (mxIsSingle(a)) {
        args->single = 1;
    }
    if (mxGetNumberOfElements(a) != 1U) {
        if (args->shape != NULL && !rmx_same_dims(args->shape, a)) {
            return 0;
        }
        args->shape = a;
    }
    args->slot[args->n_slots] = a;
    args->n_slots++;
    return 1;
}

static void rmx_collect(const rmx_entry *e, int nargs, const mxArray *prhs[], rmx_args *args)
{
    const size_t want = strlen(e->kinds);
    if ((size_t)nargs != want) {
        mexErrMsgIdAndTxt(RMX_ID_ARG, "%s expects %d arguments", e->name, (int)want);
        return;
    }
    for (size_t i = 0; i < want; i++) {
        int ok = 0;
        if (e->kinds[i] == 's') {
            ok = mxIsStruct(prhs[i]) && mxGetNumberOfElements(prhs[i]) == 1U &&
                 rmx_add_slot(args, mxGetField(prhs[i], 0, "omega")) &&
                 rmx_add_slot(args, mxGetField(prhs[i], 0, "zeta"));
        } else {
            ok = rmx_add_slot(args, prhs[i]);
        }
        if (!ok) {
            mexErrMsgIdAndTxt(RMX_ID_ARG, "argument %d of %s is not a real double or single array "
                              "of a matching shape", (int)i + 1, e->name);
            return;
        }
    }
}

static double rmx_load(const mxArray *a, size_t i)
{
    const size_t k = (mxGetNumberOfElements(a) == 1U) ? 0U : i;
    if (mxIsSingle(a)) {
        const float *p = (const float *)mxGetData(a);
        return (double)p[k];
    }
    return mxGetPr(a)[k];
}

static void rmx_store(void *buf, int single, size_t i, double v)
{
    if (single) {
        float *p = (float *)buf;
        p[i] = (float)v;
    } else {
        double *p = (double *)buf;
        p[i] = v;
    }
}

static mxArray *rmx_new_array(const rmx_args *args, int single, size_t extra)
{
    const mwSize nd0 = (args->shape != NULL) ? mxGetNumberOfDimensions(args->shape) : 2U;
    mwSize dims[16];
    mwSize nd = nd0;
    if (args->shape == NULL) {
        dims[0] = 1U;
        dims[1] = 1U;
    } else {
        for (mwSize i = 0; i < nd0 && i < 15U; i++) {
            dims[i] = mxGetDimensions(args->shape)[i];
        }
    }
    if (extra > 0U) {
        if (args->shape == NULL || mxGetNumberOfElements(args->shape) == 1U) {
            nd = 2U;
            dims[0] = 1U;
            dims[1] = (mwSize)extra;
        } else {
            dims[nd] = (mwSize)extra;
            nd++;
        }
    }
    return mxCreateNumericArray(nd, dims, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
}

static int rmx_read_inputs(const rmx_entry *e, const rmx_args *args, size_t i, double *in)
{
    size_t slot = 0;
    for (size_t j = 0; j < args->n_slots; j++) {
        in[j] = rmx_load(args->slot[j], i);
    }
    for (size_t j = 0; e->kinds[j] != '\0'; j++) {
        if (e->kinds[j] == 'u') {
            const double v = in[slot];
            if (!(v >= 0.0 && v <= RMX_U32_MAX && (double)(uint32_t)v == v)) {
                return 0;
            }
        }
        slot += (e->kinds[j] == 's') ? 2U : 1U;
    }
    return 1;
}

static void rmx_destroy_results(mxArray *res[2], int is_struct)
{
    mxDestroyArray(res[0]);
    if (is_struct) {
        mxDestroyArray(res[1]);
    }
}

static void rmx_store_outputs(const rmx_entry *e, mxArray *res[2], const double *out, size_t i,
                              size_t count, int single)
{
    for (size_t k = 0; k < e->n_out; k++) {
        if (e->out_kind == 2) {
            rmx_store(mxGetData(res[k]), single, i, out[k]);
        } else {
            rmx_store(mxGetData(res[0]), single, i + (k * count), out[k]);
        }
    }
}

static void rmx_run(const rmx_entry *e, const rmx_args *args, mxArray *plhs[], int nlhs)
{
    const size_t count = (args->shape != NULL) ? mxGetNumberOfElements(args->shape) : 1U;
    const int single = args->single;
    const int is_struct = (e->out_kind == 2);
    const char *names[2] = {"omega", "zeta"};
    mxArray *res[2] = {NULL, NULL};
    res[0] = rmx_new_array(args, single, (e->out_kind == 1) ? e->n_out : 0U);
    if (is_struct) {
        res[1] = rmx_new_array(args, single, 0U);
    }
    for (size_t i = 0; i < count; i++) {
        double in[RMX_MAX_SLOTS] = {0.0};
        double out[RMX_MAX_OUT] = {0.0};
        rm_dynamics_error_detail detail;
        (void)memset(&detail, 0, sizeof detail);
        if (!rmx_read_inputs(e, args, i, in)) {
            mexErrMsgIdAndTxt(RMX_ID_ARG, "an unsigned integer argument of %s is out of range",
                              e->name);
            return;
        }
        const int32_t status = single ? e->f32(in, out, &detail) : e->f64(in, out, &detail);
        if (status != 0) {
            rmx_destroy_results(res, is_struct);
            rmx_status_error(status, &detail, plhs, nlhs);
            return;
        }
        rmx_store_outputs(e, res, out, i, count, single);
    }
    plhs[0] = res[0];
    if (is_struct) {
        plhs[0] = mxCreateStructMatrix(1, 1, 2, names);
        mxSetField(plhs[0], 0, "omega", res[0]);
        mxSetField(plhs[0], 0, "zeta", res[1]);
    }
}

static int rmx_buffer_call(const char *name, int nargs, const mxArray **args, mxArray *plhs[],
                           int nlhs)
{
    for (size_t i = 0; i < RMX_BUFFER_COUNT; i++) {
        if (strcmp(name, rmx_buffers[i].name) != 0) {
            continue;
        }
        if ((size_t)nargs != rmx_buffers[i].nargs) {
            mexErrMsgIdAndTxt(RMX_ID_ARG, "wrong argument count for %s", name);
            return 1;
        }
        int single = 0;
        for (int j = 0; j < nargs; j++) {
            single = single || mxIsSingle(args[j]);
            if (mxIsStruct(args[j])) {
                if (mxGetNumberOfElements(args[j]) != 1U) {
                    mexErrMsgIdAndTxt(RMX_ID_ARG, "expected one system");
                    return 1;
                }
                const mxArray *omega = mxGetField(args[j], 0, "omega");
                const mxArray *zeta = mxGetField(args[j], 0, "zeta");
                (void)rmx_scalar(omega);
                (void)rmx_scalar(zeta);
                single = single || mxIsSingle(omega) || mxIsSingle(zeta);
            }
        }
        rm_dynamics_error_detail detail = {0};
        mxArray **out = &plhs[0];
        const int32_t status = single ? rmx_buffers[i].f32(args, out, &detail) :
                                       rmx_buffers[i].f64(args, out, &detail);
        if (status != 0) {
            mxDestroyArray(*out);
            *out = NULL;
            rmx_status_error(status, &detail, plhs, nlhs);
        }
        return 1;
    }
    return 0;
}

static void rmx_list(mxArray *plhs[])
{
    mxArray *cells = mxCreateCellMatrix(RMX_COUNT + RMX_BUFFER_COUNT, 1);
    for (size_t i = 0; i < RMX_COUNT; i++) {
        mxSetCell(cells, (mwIndex)i, mxCreateString(rmx_table[i].name));
    }
    for (size_t i = 0; i < RMX_BUFFER_COUNT; i++) {
        mxSetCell(cells, (mwIndex)(RMX_COUNT + i), mxCreateString(rmx_buffers[i].name));
    }
    plhs[0] = cells;
}

/* Numbers with an uncertainty: ("uncertain", name, values, std_devs [, cycles]). The result has one
 * row for each output: value, std_dev, note, then the gradient. Independent inputs. */
static void rmx_uncertain(int nrhs, const mxArray *prhs[], mxArray *plhs[], int nlhs)
{
    char fname[64];
    if (nrhs < 3 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], fname, sizeof fname) != 0) {
        mexErrMsgIdAndTxt(RMX_ID_ARG, "uncertain: a function name, values and std_dev are needed");
        return;
    }
    size_t at = RMU_COUNT;
    for (size_t i = 0; i < RMU_COUNT; i++) {
        if (strcmp(rmu_table[i].name, fname) == 0) {
            at = i;
        }
    }
    if (at == RMU_COUNT) {
        mexErrMsgIdAndTxt(RMX_ID_ARG, "%s does not take numbers with an uncertainty", fname);
        return;
    }
    const size_t n_in = rmu_table[at].n_in;
    const size_t n_out = rmu_table[at].n_out;
    double *values = rmx_vector(prhs[1], n_in, 0);
    double *devs = rmx_vector(prhs[2], n_in, 0);
    double cycles = 0.0;
    if (nrhs > 3) {
        cycles = rmx_scalar(prhs[3]);
        if (!(cycles >= 0.0 && cycles <= RMX_U32_MAX)) {
            mexErrMsgIdAndTxt(RMX_ID_ARG, "cycles is out of range");
            return;
        }
    }
    double *ov = mxCalloc(n_out + 1U, sizeof(double));
    double *os = mxCalloc(n_out + 1U, sizeof(double));
    int32_t *note = mxCalloc(n_out + 1U, sizeof(int32_t));
    double *grad = mxCalloc(rmx_product(n_out, n_in) + 1U, sizeof(double));
    rm_dynamics_error_detail detail;
    (void)memset(&detail, 0, sizeof detail);
    const int32_t status =
        rmu_table[at].f64(values, devs, ov, os, note, grad, (uint32_t)cycles, &detail);
    if (status != 0) {
        rmx_status_error(status, &detail, plhs, nlhs);
        return;
    }
    mxArray *result = mxCreateDoubleMatrix((mwSize)n_out, (mwSize)(n_in + 3U), mxREAL);
    double *data = mxGetPr(result);
    for (size_t k = 0; k < n_out; k++) {
        data[k] = ov[k];
        data[n_out + k] = os[k];
        data[(2U * n_out) + k] = (double)note[k];
        for (size_t j = 0; j < n_in; j++) {
            data[((3U + j) * n_out) + k] = grad[(k * n_in) + j];
        }
    }
    plhs[0] = result;
}

static void rmx_dispatch(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
        mexErrMsgIdAndTxt(RMX_ID_ARG, "the first argument is a function name");
        return;
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_dynamics_version());
        return;
    }
    if (strcmp(name, "functions") == 0) {
        rmx_list(plhs);
        return;
    }
    if (strcmp(name, "uncertain_labels") == 0 && nrhs == 2 && mxIsChar(prhs[1])) {
        char fname[64];
        plhs[0] = mxCreateString("");
        if (mxGetString(prhs[1], fname, sizeof fname) == 0) {
            for (size_t i = 0; i < RMU_COUNT; i++) {
                if (strcmp(rmu_table[i].name, fname) == 0) {
                    mxDestroyArray(plhs[0]);
                    plhs[0] = mxCreateString(rmu_table[i].labels);
                }
            }
        }
        return;
    }
    if (strcmp(name, "uncertain") == 0) {
        rmx_uncertain(nrhs - 1, &prhs[1], plhs, nlhs);
        return;
    }
    if (rmx_buffer_call(name, nrhs - 1, &prhs[1], plhs, nlhs)) {
        return;
    }
    const rmx_entry *e = rmx_find(name);
    if (e == NULL) {
        mexErrMsgIdAndTxt(RMX_ID_ARG, "unknown function %s", name);
        return;
    }
    rmx_args args;
    (void)memset(&args, 0, sizeof args);
    rmx_collect(e, nrhs - 1, &prhs[1], &args);
    rmx_run(e, &args, plhs, nlhs);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    rmx_dispatch(nlhs, plhs, nrhs, prhs);
    if (nlhs >= 2 && plhs[1] == NULL) {
        plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL);
    }
}
