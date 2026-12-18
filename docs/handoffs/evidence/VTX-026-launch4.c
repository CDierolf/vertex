/* try-078: sets up a probe's standard descriptors, limits and policy, then
   execs it. It writes nothing and opens nothing but what it is told to.
     launch [-c FD]... [-p FD]... [-f KIND:FD]... [-n SOFT:HARD]
            [-s none|sockerr|sockkill|epollerr|epollkill] -- PROGRAM ARG...
   -c FD       close FD
   -p FD       put "/" opened O_PATH on FD (the parent's unusable descriptor)
   -f KIND:FD  put a filler of KIND on FD, without close-on-exec, so that it
               survives exec (to show what a command does with it):
               epoll, dgram (unbound AF_UNIX datagram), stream (unconnected
               AF_UNIX stream), eventfd, devnull (O_RDWR), dir ("/" O_RDONLY),
               piperead (read end, writer closed), memfd (sealed, empty)
   -n S:H      RLIMIT_NOFILE soft S, hard H (set last, after the descriptors)
   -s POLICY   a seccomp filter: socket(2) or epoll_create1(2) fails with
               EPERM (…err) or kills the process (…kill); needs no_new_privs
   Exit status 90-99 if the set-up itself fails (the probe never ran). */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <linux/audit.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <sys/epoll.h>
#include <sys/eventfd.h>
#include <sys/mman.h>
#include <sys/prctl.h>
#include <sys/resource.h>
#include <sys/socket.h>
#include <sys/syscall.h>
#include <unistd.h>

static int place(int fd, int target) {
    if (fd < 0) return -1;
    if (fd == target) return 0;
    if (dup2(fd, target) < 0) return -1;
    close(fd);
    return 0;
}
static int filler(const char *kind) {
    if (!strcmp(kind, "epoll")) return epoll_create1(0);
    if (!strcmp(kind, "dgram")) return socket(AF_UNIX, SOCK_DGRAM, 0);
    if (!strcmp(kind, "stream")) return socket(AF_UNIX, SOCK_STREAM, 0);
    if (!strcmp(kind, "eventfd")) return eventfd(0, 0);
    if (!strcmp(kind, "devnull")) return open("/dev/null", O_RDWR);
    if (!strcmp(kind, "dir")) return open("/", O_RDONLY | O_DIRECTORY);
    if (!strcmp(kind, "piperead")) { int p[2]; if (pipe(p)) return -1; close(p[1]); return p[0]; }
    if (!strcmp(kind, "memfd")) {
        int m = memfd_create("filler", MFD_ALLOW_SEALING);
        if (m >= 0) fcntl(m, F_ADD_SEALS, F_SEAL_SEAL | F_SEAL_SHRINK | F_SEAL_GROW | F_SEAL_WRITE);
        return m;
    }
    return -1;
}
/* try-090: launch3.c with two more actions, nomem (ENOMEM) and again (EAGAIN).
   review-75b: NAME is <call><action>. call: sock, epoll, fcntl, getfl
   (fcntl with cmd F_GETFL only), poll (poll and ppoll). action: err (EPERM),
   kill (SECCOMP_RET_KILL_PROCESS), inval (EINVAL), nosys (ENOSYS). */
static int policy(const char *p) {
    if (!strcmp(p, "none")) return 0;
    int nr = __NR_epoll_create1, nr2 = -1, argcheck = 0;
    if (!strncmp(p, "sock", 4)) nr = __NR_socket;
    else if (!strncmp(p, "fcntl", 5)) nr = __NR_fcntl;
    else if (!strncmp(p, "getfl", 5)) { nr = __NR_fcntl; argcheck = 1; }
    else if (!strncmp(p, "poll", 4)) { nr = __NR_poll; nr2 = __NR_ppoll; }
    else if (strncmp(p, "epoll", 5)) return -1;
    if (nr2 < 0) nr2 = nr;
    unsigned int action = strstr(p, "kill") ? SECCOMP_RET_KILL_PROCESS
        : strstr(p, "inval") ? (SECCOMP_RET_ERRNO | EINVAL) : strstr(p, "nosys") ? (SECCOMP_RET_ERRNO | ENOSYS)
        : strstr(p, "nomem") ? (SECCOMP_RET_ERRNO | ENOMEM) : strstr(p, "again") ? (SECCOMP_RET_ERRNO | EAGAIN)
        : (SECCOMP_RET_ERRNO | EPERM);
    struct sock_filter f[10] = {
        BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, arch)),
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, AUDIT_ARCH_X86_64, 1, 0),
        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),
        BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, nr)),
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, (unsigned)nr, 1, 0),
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, (unsigned)nr2, 0, 3),
        BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, args[1])),
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, F_GETFL, 0, 1),
        BPF_STMT(BPF_RET | BPF_K, action),
        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),
    };
    if (!argcheck) f[6] = (struct sock_filter)BPF_STMT(BPF_JMP | BPF_JA, 1);
    struct sock_fprog prog = { 10, f };
    if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0) return -1;
    return prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &prog);
}
int main(int argc, char **argv) {
    const char *pol = "none"; long soft = -1, hard = -1; int i = 1;
    /* first pass: O_PATH and fillers (they need free descriptors), then closes */
    for (; i < argc && strcmp(argv[i], "--"); i += 2) {
        if (i + 1 >= argc) return 90;
        const char *o = argv[i], *v = argv[i + 1];
        if (!strcmp(o, "-p")) { if (place(open("/", O_PATH), atoi(v))) return 91; }
        else if (!strcmp(o, "-f")) {
            const char *colon = strchr(v, ':'); if (!colon) return 90;
            char kind[32]; size_t k = colon - v; if (k >= sizeof kind) return 90;
            memcpy(kind, v, k); kind[k] = 0;
            if (place(filler(kind), atoi(colon + 1))) return 92;
        }
        else if (!strcmp(o, "-c")) { /* later */ }
        else if (!strcmp(o, "-n")) { soft = atol(v); const char *c = strchr(v, ':'); hard = c ? atol(c + 1) : soft; }
        else if (!strcmp(o, "-s")) pol = v;
        else return 90;
    }
    if (i >= argc) return 90;
    for (int j = 1; j < i; j += 2) if (!strcmp(argv[j], "-c")) close(atoi(argv[j + 1]));
    if (policy(pol)) return 93;
    if (soft >= 0) { struct rlimit r = { (rlim_t)soft, (rlim_t)hard }; if (setrlimit(RLIMIT_NOFILE, &r)) return 94; }
    execv(argv[i + 1], argv + i + 1);
    return 95;
}
