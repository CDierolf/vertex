/* VTX-026, the implementing step: start-up time, as E66 measured it with
   try-069's s7/timing (lost with its scratch directory; this is rebuilt
   from its account in try-090's RESULTS.md, section 11): N runs of each
   binary, interleaved, from fork to the end of waitpid, in microseconds;
   standard input the source, standard output and standard error /dev/null,
   or, with -c, standard input closed in the child before exec. Prints, for
   each binary, the median and the quartiles and the statuses seen.

     gcc -O2 -o timing VTX-026-timing.c
     timing [-c] N SOURCE BINARY... -- ARGUMENT...                       */
#define _GNU_SOURCE
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static int compare(const void *a, const void *b) {
    double x = *(const double *)a, y = *(const double *)b;
    return (x > y) - (x < y);
}

static double now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * 1e6 + t.tv_nsec / 1e3;
}

int main(int argc, char **argv) {
    int i = 1, closed = 0;
    if (i < argc && !strcmp(argv[i], "-c")) { closed = 1; i++; }
    if (argc - i < 4) { fprintf(stderr, "usage: timing [-c] N SOURCE BINARY... -- ARGUMENT...\n"); return 64; }
    int runs = atoi(argv[i++]);
    const char *source = argv[i++];
    int first = i, count = 0;
    while (i < argc && strcmp(argv[i], "--")) { i++; count++; }
    if (i >= argc || count == 0 || runs <= 0) { fprintf(stderr, "timing: no binary, or no --\n"); return 64; }
    char **rest = argv + i + 1;
    int nrest = argc - i - 1;
    double *times = calloc((size_t)runs * count, sizeof *times);
    int statuses[256 * 64] = {0};
    if (!times || count > 64) return 70;
    for (int r = 0; r < runs; r++) {
        for (int b = 0; b < count; b++) {
            char *args[64];
            args[0] = argv[first + b];
            for (int k = 0; k < nrest && k < 62; k++) args[k + 1] = rest[k];
            args[nrest < 62 ? nrest + 1 : 63] = NULL;
            double start = now();
            pid_t pid = fork();
            if (pid == 0) {
                int in = open(source, O_RDONLY), null = open("/dev/null", O_RDWR);
                if (in < 0 || null < 0) _exit(90);
                dup2(in, 0); dup2(null, 1); dup2(null, 2);
                close(in); close(null);
                if (closed) close(0);
                execv(args[0], args);
                _exit(91);
            }
            int status = 0;
            if (pid < 0 || waitpid(pid, &status, 0) < 0) return 71;
            times[b * runs + r] = now() - start;
            int code = WIFEXITED(status) ? WEXITSTATUS(status) : 128 + WTERMSIG(status);
            statuses[b * 256 + (code & 255)]++;
        }
    }
    for (int b = 0; b < count; b++) {
        double *t = times + (size_t)b * runs;
        qsort(t, runs, sizeof *t, compare);
        printf("%s: median %.1f us (q1 %.1f, q3 %.1f), %d runs, statuses", argv[first + b], t[runs / 2], t[runs / 4],
               t[3 * runs / 4], runs);
        for (int s = 0; s < 256; s++) if (statuses[b * 256 + s]) printf(" %d x%d", s, statuses[b * 256 + s]);
        printf("\n");
    }
    return 0;
}
