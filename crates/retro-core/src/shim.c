/*
 * C helpers for RetroHub's libretro frontend.
 *
 * 1. retrohub_log_printf: libretro's log callback is printf-style variadic,
 *    which stable Rust cannot define. Format here, hand Rust a string.
 *
 * 2. Crash guard: cores are third-party C/C++ and a bad ROM can make one
 *    dereference garbage. Calls into the core run inside sigsetjmp(); a
 *    SIGSEGV/SIGBUS/SIGILL/SIGFPE raised on that same thread jumps back so the
 *    frontend can report the crash instead of dying. The crashed core is then
 *    abandoned (never called again). Faults outside a guarded call are passed
 *    to the previously installed handler (Rust's stack-overflow handler, or
 *    the default action).
 *
 *    On Windows the same guarantee comes from structured exception handling:
 *    each guarded call runs inside __try/__except, which catches access
 *    violations, illegal instructions, integer division by zero and stack
 *    overflow raised on that thread (cores built with MinGW carry the x64
 *    unwind tables SEH needs). The codes map onto the POSIX signal numbers so
 *    the Rust side reports both platforms the same way.
 */
#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifdef _WIN32
#include <windows.h>
#include <malloc.h>
#else
#include <setjmp.h>
#include <signal.h>
#include <pthread.h>
#endif

/* ------------------------------------------------------------------ log */

extern void retrohub_log_message(int level, const char *msg);

void retrohub_log_printf(int level, const char *fmt, ...)
{
    char buf[2048];
    va_list ap;
    if (!fmt)
        return;
    va_start(ap, fmt);
    vsnprintf(buf, sizeof(buf), fmt, ap);
    va_end(ap);
    retrohub_log_message(level, buf);
}

/* ---------------------------------------------------------- crash guard */

#ifdef _WIN32

#define RH_SIGILL 4
#define RH_SIGFPE 8
#define RH_SIGSEGV 11
#define RH_STACK_OVERFLOW 100

static int code_to_sig(DWORD code)
{
    switch (code) {
    case EXCEPTION_ACCESS_VIOLATION:
    case EXCEPTION_ARRAY_BOUNDS_EXCEEDED:
    case EXCEPTION_DATATYPE_MISALIGNMENT:
    case EXCEPTION_IN_PAGE_ERROR:
        return RH_SIGSEGV;
    case EXCEPTION_ILLEGAL_INSTRUCTION:
    case EXCEPTION_PRIV_INSTRUCTION:
        return RH_SIGILL;
    case EXCEPTION_INT_DIVIDE_BY_ZERO:
    case EXCEPTION_INT_OVERFLOW:
        return RH_SIGFPE;
    case EXCEPTION_STACK_OVERFLOW:
        return RH_STACK_OVERFLOW;
    default:
        return 0;
    }
}

/* Only fatal faults are caught; C++ exceptions and the rest keep searching. */
static int guard_filter(DWORD code, int *sig)
{
    *sig = code_to_sig(code);
    return *sig ? EXCEPTION_EXECUTE_HANDLER : EXCEPTION_CONTINUE_SEARCH;
}

static int guard_caught(int sig)
{
    if (sig == RH_STACK_OVERFLOW)
        _resetstkoflw(); /* re-arm the guard page */
    return sig;
}

/* Reserve stack for handling a stack overflow on this thread. */
void retrohub_crash_guard_init_thread(void)
{
    ULONG guarantee = 64 * 1024;
    SetThreadStackGuarantee(&guarantee);
}

int retrohub_guard_void(void (*fn)(void))
{
    int sig = 0;
    __try {
        fn();
    } __except (guard_filter(GetExceptionCode(), &sig)) {
        return guard_caught(sig);
    }
    return 0;
}

int retrohub_guard_bool_ptr(bool (*fn)(const void *), const void *arg, bool *out)
{
    int sig = 0;
    __try {
        *out = fn(arg);
    } __except (guard_filter(GetExceptionCode(), &sig)) {
        return guard_caught(sig);
    }
    return 0;
}

int retrohub_guard_bool_ptr_size(bool (*fn)(void *, size_t), void *arg, size_t size, bool *out)
{
    int sig = 0;
    __try {
        *out = fn(arg, size);
    } __except (guard_filter(GetExceptionCode(), &sig)) {
        return guard_caught(sig);
    }
    return 0;
}

int retrohub_guard_size(size_t (*fn)(void), size_t *out)
{
    int sig = 0;
    __try {
        *out = fn();
    } __except (guard_filter(GetExceptionCode(), &sig)) {
        return guard_caught(sig);
    }
    return 0;
}

#else /* POSIX: sigsetjmp + signal handlers */

static __thread sigjmp_buf *guard_jmp = NULL;
static __thread volatile sig_atomic_t guard_sig = 0;
static struct sigaction old_actions[32];
static pthread_once_t install_once = PTHREAD_ONCE_INIT;
static const int guarded_signals[] = { SIGSEGV, SIGBUS, SIGILL, SIGFPE };

static void crash_handler(int sig, siginfo_t *info, void *uctx)
{
    if (guard_jmp) {
        guard_sig = sig;
        siglongjmp(*guard_jmp, sig);
    }
    /* Not ours: chain to the previous handler. */
    struct sigaction *old = &old_actions[sig];
    if (old->sa_flags & SA_SIGINFO) {
        if (old->sa_sigaction) {
            old->sa_sigaction(sig, info, uctx);
            return;
        }
    } else if (old->sa_handler != SIG_DFL && old->sa_handler != SIG_IGN && old->sa_handler) {
        old->sa_handler(sig);
        return;
    }
    signal(sig, SIG_DFL);
    raise(sig);
}

static void install_handlers(void)
{
    for (size_t i = 0; i < sizeof(guarded_signals) / sizeof(guarded_signals[0]); i++) {
        int sig = guarded_signals[i];
        struct sigaction sa;
        memset(&sa, 0, sizeof(sa));
        sa.sa_sigaction = crash_handler;
        sa.sa_flags = SA_SIGINFO | SA_ONSTACK | SA_NODEFER;
        sigemptyset(&sa.sa_mask);
        sigaction(sig, &sa, &old_actions[sig]);
    }
}

/* Install handlers (once per process) and an alternate signal stack for the
 * calling thread, so even a core stack overflow can be caught. */
void retrohub_crash_guard_init_thread(void)
{
    pthread_once(&install_once, install_handlers);
    stack_t ss;
    memset(&ss, 0, sizeof(ss));
    if (sigaltstack(NULL, &ss) == 0 && (ss.ss_flags & SS_DISABLE)) {
        size_t size = 256 * 1024;
        ss.ss_sp = malloc(size);
        if (ss.ss_sp) {
            ss.ss_size = size;
            ss.ss_flags = 0;
            sigaltstack(&ss, NULL);
        }
    }
}

/* Each guarded call returns 0 on success or the signal number. */

int retrohub_guard_void(void (*fn)(void))
{
    sigjmp_buf jb;
    sigjmp_buf *prev = guard_jmp;
    if (sigsetjmp(jb, 1) == 0) {
        guard_jmp = &jb;
        fn();
        guard_jmp = prev;
        return 0;
    }
    guard_jmp = prev;
    return (int)guard_sig;
}

int retrohub_guard_bool_ptr(bool (*fn)(const void *), const void *arg, bool *out)
{
    sigjmp_buf jb;
    sigjmp_buf *prev = guard_jmp;
    if (sigsetjmp(jb, 1) == 0) {
        guard_jmp = &jb;
        *out = fn(arg);
        guard_jmp = prev;
        return 0;
    }
    guard_jmp = prev;
    return (int)guard_sig;
}

int retrohub_guard_bool_ptr_size(bool (*fn)(void *, size_t), void *arg, size_t size, bool *out)
{
    sigjmp_buf jb;
    sigjmp_buf *prev = guard_jmp;
    if (sigsetjmp(jb, 1) == 0) {
        guard_jmp = &jb;
        *out = fn(arg, size);
        guard_jmp = prev;
        return 0;
    }
    guard_jmp = prev;
    return (int)guard_sig;
}

int retrohub_guard_size(size_t (*fn)(void), size_t *out)
{
    sigjmp_buf jb;
    sigjmp_buf *prev = guard_jmp;
    if (sigsetjmp(jb, 1) == 0) {
        guard_jmp = &jb;
        *out = fn();
        guard_jmp = prev;
        return 0;
    }
    guard_jmp = prev;
    return (int)guard_sig;
}

#endif

/* ---- Optional GL call tracer (RETROHUB_GL_TRACE=1), for diagnosing HW cores. ---- */
typedef unsigned int GLenum_t;
typedef void (*fn_getiv)(GLenum_t, int *);
typedef GLenum_t (*fn_geterr)(void);
static fn_getiv tr_getiv;
static fn_geterr tr_geterr;
static void (*tr_draw_arrays)(GLenum_t, int, int);
static void (*tr_draw_elements)(GLenum_t, int, GLenum_t, const void *);
static void (*tr_bind_fb)(GLenum_t, unsigned);
static void (*tr_blit)(int, int, int, int, int, int, int, int, unsigned, GLenum_t);
static void (*tr_clear)(unsigned);
static GLenum_t (*tr_check)(GLenum_t);
static void (*tr_viewport)(int, int, int, int);
static int tr_budget = 20000;

static int tr_fb(void) { int v = -1; if (tr_getiv) tr_getiv(0x8CA6, &v); return v; }
static unsigned tr_err(void) { return tr_geterr ? tr_geterr() : 0; }
#define TR(...) do { if (tr_budget > 0) { tr_budget--; fprintf(stderr, "[gltrace] " __VA_ARGS__); } } while (0)

static void w_draw_arrays(GLenum_t m, int f, int c) { tr_draw_arrays(m, f, c); TR("DrawArrays mode=%u count=%d fb=%d err=0x%x\n", m, c, tr_fb(), tr_err()); }
static void w_draw_elements(GLenum_t m, int c, GLenum_t t, const void *i) { tr_draw_elements(m, c, t, i); TR("DrawElements count=%d fb=%d err=0x%x\n", c, tr_fb(), tr_err()); }
static void w_bind_fb(GLenum_t t, unsigned f) { tr_bind_fb(t, f); TR("BindFramebuffer 0x%x %u err=0x%x\n", t, f, tr_err()); }
static void w_blit(int a, int b, int c, int d, int e, int f, int g, int h, unsigned mask, GLenum_t filt) {
    int rd = -1; if (tr_getiv) tr_getiv(0x8CAA, &rd);
    tr_blit(a, b, c, d, e, f, g, h, mask, filt);
    TR("BlitFramebuffer %d,%d-%d,%d -> %d,%d-%d,%d mask=0x%x filter=0x%x read=%d draw=%d err=0x%x\n", a, b, c, d, e, f, g, h, mask, filt, rd, tr_fb(), tr_err());
}
static void w_clear(unsigned m) { tr_clear(m); TR("Clear 0x%x fb=%d err=0x%x\n", m, tr_fb(), tr_err()); }
static GLenum_t w_check(GLenum_t t) { GLenum_t r = tr_check(t); TR("CheckFramebufferStatus 0x%x -> 0x%x\n", t, r); return r; }
static void w_viewport(int x, int y, int w, int h) { tr_viewport(x, y, w, h); TR("Viewport %d,%d %dx%d fb=%d\n", x, y, w, h, tr_fb()); }

/* Returns a tracing wrapper for `name` (storing `real`), or `real` unchanged. */
void *retrohub_gltrace_wrap(const char *name, void *real, void *getiv, void *geterr) {
    if (!real) return real;
    tr_getiv = (fn_getiv)getiv;
    tr_geterr = (fn_geterr)geterr;
#define WRAP(n, store, wrapper) if (!strcmp(name, n)) { *(void **)&store = real; return (void *)wrapper; }
    WRAP("glDrawArrays", tr_draw_arrays, w_draw_arrays)
    WRAP("glDrawElements", tr_draw_elements, w_draw_elements)
    WRAP("glBindFramebuffer", tr_bind_fb, w_bind_fb)
    WRAP("glBlitFramebuffer", tr_blit, w_blit)
    WRAP("glClear", tr_clear, w_clear)
    WRAP("glCheckFramebufferStatus", tr_check, w_check)
    WRAP("glViewport", tr_viewport, w_viewport)
#undef WRAP
    return real;
}
