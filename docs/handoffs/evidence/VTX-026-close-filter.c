/* VTX-026 (R75-GPT-2, R75d-1): a seccomp filter on close(2) and nothing
   else, to put a call that B2R's start adds to today's command in front of
   a filter. VTX_CLOSE=ACTION:FD says what it does: ACTION is kill
   (SECCOMP_RET_KILL_PROCESS: SIGSYS, status 159) or err (the call fails
   with EPERM); FD is a descriptor number, compared with the low 32 bits of
   close's argument, which is what the kernel takes, or "all" for every
   close. Every other call passes.

   As a preloaded library, the filter is installed after the dynamic loader
   has opened, relocated and initialised the libraries it loaded, and
   before the program's own initialisation runs:
     gcc -O2 -shared -fPIC -o close-filter.so VTX-026-close-filter.c
     VTX_CLOSE=kill:1 LD_PRELOAD=./close-filter.so launch4 -c 1 -- vertex ...
   It installs itself only in a process whose argv[0]'s last component
   begins with "vertex", so the launcher that the same LD_PRELOAD reaches
   is left alone; and it exits with status 96 if VTX_CLOSE is missing or
   malformed or the filter cannot be installed, so a run without it is
   visible.

   As a program, run by the launcher after it has set the descriptors, the
   filter is installed before exec and so also sees the command's loader:
     gcc -O2 -DPREEXEC -o close-preexec VTX-026-close-filter.c
     launch4 -c 1 -- ./close-preexec kill:1 vertex ...
   It exits with 96 where it cannot install the filter and 97 where the
   exec fails.

   try-093 measured R75-GPT-2 with two sources that build these same nine
   instructions, the descriptor fixed when built (-DFD=N, -DKILL); this
   file takes it from the environment instead, so that one library serves
   every case. */
#define _GNU_SOURCE
#include <errno.h>
#include <linux/audit.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/syscall.h>
#include <unistd.h>

static int install(const char *spec) {
    unsigned action;
    if (spec == NULL) return -1;
    if (strncmp(spec, "kill:", 5) == 0) action = SECCOMP_RET_KILL_PROCESS;
    else if (strncmp(spec, "err:", 4) == 0) action = SECCOMP_RET_ERRNO | EPERM;
    else return -1;
    const char *fd = strchr(spec, ':') + 1;
    struct sock_filter f[] = {
        /* 0 */ BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, arch)),
        /* 1 */ BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, AUDIT_ARCH_X86_64, 1, 0),
        /* 2 */ BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),
        /* 3 */ BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, nr)),
        /* 4 */ BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, __NR_close, 0, 3),
        /* 5 */ BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, args[0])),
        /* 6 */ BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 0, 0, 1),
        /* 7 */ BPF_STMT(BPF_RET | BPF_K, 0),
        /* 8 */ BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),
    };
    if (strcmp(fd, "all") == 0) {
        f[5] = (struct sock_filter)BPF_JUMP(BPF_JMP | BPF_JA, 1, 0, 0);
    } else {
        char *end;
        unsigned long n = strtoul(fd, &end, 10);
        if (*fd == '\0' || *end != '\0' || n > 0xffffffffUL) return -1;
        f[6].k = (unsigned)n;
    }
    f[7].k = action;
    struct sock_fprog prog = { sizeof f / sizeof f[0], f };
    if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0) return -1;
    return prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &prog);
}

#ifdef PREEXEC
int main(int argc, char **argv) {
    if (argc < 3 || install(argv[1]) != 0) _exit(96);
    execv(argv[2], argv + 2);
    _exit(97);
}
#else
__attribute__((constructor)) static void start(int argc, char **argv, char **envp) {
    (void)envp;
    if (argc < 1 || argv == NULL || argv[0] == NULL) return;
    const char *base = strrchr(argv[0], '/');
    base = base ? base + 1 : argv[0];
    if (strncmp(base, "vertex", 6) != 0) return;
    if (install(getenv("VTX_CLOSE")) != 0) _exit(96);
}
#endif
