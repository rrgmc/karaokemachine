// Put into an app on a simulator by update-test.sh, so that the app sees no network but this computer's
// own.
//
// A simulator has the network of its Mac, and the web-based remote on iOS asks every address on it for a
// karaoke machine. A test must not find the machine that somebody has at home.

#include <arpa/inet.h>
#include <errno.h>
#include <ifaddrs.h>
#include <net/if.h>
#include <netinet/in.h>
#include <sys/socket.h>

static int loopback_getifaddrs(struct ifaddrs **list) {
  int answer = getifaddrs(list);
  if (answer != 0) return answer;
  // Only the links change. `freeifaddrs` frees the list as one piece.
  struct ifaddrs **next = list;
  while (*next) {
    if ((*next)->ifa_flags & IFF_LOOPBACK) next = &(*next)->ifa_next;
    else if (next == list) {
      // The first entry is what `freeifaddrs` is given, so it stays, without an address.
      (*next)->ifa_addr = NULL;
      next = &(*next)->ifa_next;
    } else *next = (*next)->ifa_next;
  }
  return answer;
}

static int loopback_connect(int socket, const struct sockaddr *to, socklen_t length) {
  int outside = 0;
  if (to && to->sa_family == AF_INET)
    outside = (ntohl(((const struct sockaddr_in *)to)->sin_addr.s_addr) >> 24) != 127;
  if (to && to->sa_family == AF_INET6)
    outside = !IN6_IS_ADDR_LOOPBACK(&((const struct sockaddr_in6 *)to)->sin6_addr);
  if (outside) {
    errno = ENETUNREACH;
    return -1;
  }
  return connect(socket, to, length);
}

__attribute__((used, section("__DATA,__interpose"))) static const struct {
  const void *ours, *theirs;
} replaced[] = {
    {(const void *)loopback_getifaddrs, (const void *)getifaddrs},
    {(const void *)loopback_connect, (const void *)connect},
};
