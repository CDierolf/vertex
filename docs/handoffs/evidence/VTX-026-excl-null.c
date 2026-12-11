/* review-75b: a /dev/null that admits one open at a time, as a device that
   allows a single opener does (EBUSY for a second open while one is open).
   Preloaded. Wraps open, open64, openat, openat64 and close. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <stdarg.h>
#include <string.h>
#include <unistd.h>
static int held[64]; static int nheld;
static int isnull(const char *p) { return p && !strcmp(p, "/dev/null"); }
static int busy(void) { return nheld > 0; }
static void hold(int fd) { if (fd >= 0 && nheld < 64) held[nheld++] = fd; }
#define WRAP(name, ...) \
  int name(const char *p, int fl, ...) { \
    static int (*real)(const char *, int, ...); if (!real) real = dlsym(RTLD_NEXT, #name); \
    mode_t m = 0; if (fl & (O_CREAT | O_TMPFILE)) { va_list a; va_start(a, fl); m = va_arg(a, mode_t); va_end(a); } \
    if (isnull(p) && busy()) { errno = EBUSY; return -1; } \
    int fd = real(p, fl, m); if (isnull(p)) hold(fd); return fd; }
WRAP(open)
WRAP(open64)
#define WRAPAT(name) \
  int name(int d, const char *p, int fl, ...) { \
    static int (*real)(int, const char *, int, ...); if (!real) real = dlsym(RTLD_NEXT, #name); \
    mode_t m = 0; if (fl & (O_CREAT | O_TMPFILE)) { va_list a; va_start(a, fl); m = va_arg(a, mode_t); va_end(a); } \
    if (isnull(p) && busy()) { errno = EBUSY; return -1; } \
    int fd = real(d, p, fl, m); if (isnull(p)) hold(fd); return fd; }
WRAPAT(openat)
WRAPAT(openat64)
int close(int fd) {
    static int (*real)(int); if (!real) real = dlsym(RTLD_NEXT, "close");
    for (int i = 0; i < nheld; i++) if (held[i] == fd) { held[i] = held[--nheld]; break; }
    return real(fd);
}
