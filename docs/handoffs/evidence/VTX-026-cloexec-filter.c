/* VTX-026 (R75-GPT-1): a seccomp filter that acts on open(2) and openat(2)
   only when their flags hold O_CLOEXEC, and lets every other call through.
   It is installed by this library's constructor, so after the dynamic loader
   has opened and relocated every library (the loader's own opens carry
   O_CLOEXEC, and a filter installed before exec would stop the loader, 127,
   which says nothing about the command's start). Preload it with LD_PRELOAD.

   It installs the filter only in a process whose argv[0]'s last component
   begins with "vertex": the launcher, which the same LD_PRELOAD reaches
   before it execs the command, is left alone, and so is its exec.

     gcc -O2 -shared -fPIC -o cloexec-err.so  cloexec-filter.c   (EPERM)
     gcc -O2 -shared -fPIC -DKILL -o cloexec-kill.so cloexec-filter.c
                                         (SECCOMP_RET_KILL_PROCESS, SIGSYS)

   If the filter cannot be installed, the process exits with status 96
   before the command's code runs, so a run without the filter is visible. */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <linux/audit.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <stddef.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/syscall.h>
#include <unistd.h>

#ifdef KILL
#define ACTION SECCOMP_RET_KILL_PROCESS
#else
#define ACTION (SECCOMP_RET_ERRNO | EPERM)
#endif

__attribute__((constructor)) static void install(int argc, char **argv, char **envp) {
    (void)envp;
    if (argc < 1 || argv == NULL || argv[0] == NULL) return;
    const char *base = strrchr(argv[0], '/');
    base = base ? base + 1 : argv[0];
    if (strncmp(base, "vertex", 6) != 0) return;
    struct sock_filter f[] = {
        /* 0 */ BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, arch)),
        /* 1 */ BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, AUDIT_ARCH_X86_64, 1, 0),
        /* 2 */ BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),
        /* 3 */ BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, nr)),
        /* 4 */ BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, __NR_openat, 0, 2),
        /* 5 */ BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, args[2])),
        /* 6 */ BPF_STMT(BPF_JMP | BPF_JA, 2),
        /* 7 */ BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, __NR_open, 0, 3),
        /* 8 */ BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, args[1])),
        /* 9 */ BPF_JUMP(BPF_JMP | BPF_JSET | BPF_K, O_CLOEXEC, 0, 1),
        /* 10 */ BPF_STMT(BPF_RET | BPF_K, ACTION),
        /* 11 */ BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),
    };
    struct sock_fprog prog = { sizeof f / sizeof f[0], f };
    if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0) _exit(96);
    if (prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &prog) != 0) _exit(96);
}
