#include "Concord.h"

#include <arpa/inet.h>
#include <mach/mach.h>
#include <netinet/in.h>
#include <resolv.h>
#include <stdio.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/socket.h>
#include <unistd.h>

// The iOS SDK lacks <sys/kern_control.h>; the layout is the macOS SDK's.
struct ctl_info {
    uint32_t ctl_id;
    char ctl_name[96];
};
struct sockaddr_ctl {
    unsigned char sc_len;
    unsigned char sc_family;
    uint16_t ss_sysaddr;
    uint32_t sc_id;
    uint32_t sc_unit;
    uint32_t sc_reserved[5];
};
#define CTLIOCGINFO _IOWR('N', 3, struct ctl_info)

int32_t flc_utun_fd(void) {
    struct ctl_info info = {0};
    strlcpy(info.ctl_name, "com.apple.net.utun_control", sizeof(info.ctl_name));
    for (int fd = 0; fd <= 1024; fd++) {
        struct sockaddr_ctl peer = {0};
        socklen_t len = sizeof(peer);
        if (getpeername(fd, (struct sockaddr *)&peer, &len) != 0 || peer.sc_family != AF_SYSTEM) continue;
        if (info.ctl_id == 0 && ioctl(fd, CTLIOCGINFO, &info) != 0) continue;
        if (peer.sc_id == info.ctl_id) return fd;
    }
    return -1;
}

int32_t flc_system_dns(char *buffer, size_t capacity) {
    if (capacity == 0) return 0;
    buffer[0] = 0;
    struct __res_state state = {0};
    if (res_ninit(&state) != 0) return 0;
    union res_sockaddr_union servers[MAXNS];
    int found = res_getservers(&state, servers, MAXNS);
    int count = 0;
    for (int i = 0; i < found; i++) {
        char host[INET6_ADDRSTRLEN], entry[INET6_ADDRSTRLEN + 16];
        if (servers[i].sin.sin_family == AF_INET) {
            inet_ntop(AF_INET, &servers[i].sin.sin_addr, host, sizeof(host));
            snprintf(entry, sizeof(entry), "%s:%d", host, ntohs(servers[i].sin.sin_port));
        } else if (servers[i].sin6.sin6_family == AF_INET6 && !IN6_IS_ADDR_LINKLOCAL(&servers[i].sin6.sin6_addr)) {
            inet_ntop(AF_INET6, &servers[i].sin6.sin6_addr, host, sizeof(host));
            snprintf(entry, sizeof(entry), "[%s]:%d", host, ntohs(servers[i].sin6.sin6_port));
        } else {
            continue;
        }
        if (strlen(buffer) + strlen(entry) + 2 > capacity) break;
        if (count > 0) strlcat(buffer, ",", capacity);
        strlcat(buffer, entry, capacity);
        count++;
    }
    res_ndestroy(&state);
    return count;
}

uint64_t flc_footprint(void) {
    task_vm_info_data_t info;
    mach_msg_type_number_t count = TASK_VM_INFO_COUNT;
    if (task_info(mach_task_self(), TASK_VM_INFO, (task_info_t)&info, &count) != KERN_SUCCESS) return 0;
    return info.phys_footprint;
}
