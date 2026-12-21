/* VTX-026, the implementing step: a library named by LD_PRELOAD whose
   constructor makes a close-on-exec socket, or, with PRELOAD_LOG set in the
   environment, opens syslog's socket at once (openlog with LOG_NDELAY), so
   that the socket lands on the lowest free descriptor, a closed 0, 1 or 2
   among them, before the command's start and the Rust runtime look.

   A rebuilding, from its description, of the probe of the reviewer agent of
   b8f548b (review-75-tools/preload/libsock.so, whose source was not kept),
   which E43 and E67 ran: ADR-0012, "Not established". Unlike that probe, it
   acts only in a process whose argv[0]'s last component begins with
   "vertex", as VTX-026-cloexec-filter.c does, so that the shell and timeout
   that the same LD_PRELOAD reaches are left alone.

     gcc -O2 -shared -fPIC -o preload-sock.so VTX-026-preload-sock.c */
#define _GNU_SOURCE
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <syslog.h>

__attribute__((constructor)) static void make(int argc, char **argv, char **envp) {
    (void)envp;
    if (argc < 1 || argv == NULL || argv[0] == NULL) return;
    const char *base = strrchr(argv[0], '/');
    base = base ? base + 1 : argv[0];
    if (strncmp(base, "vertex", 6) != 0) return;
    if (getenv("PRELOAD_LOG") != NULL) {
        openlog("vtx-026", LOG_NDELAY, LOG_USER);
    } else {
        (void)socket(AF_UNIX, SOCK_DGRAM | SOCK_CLOEXEC, 0);
    }
}
