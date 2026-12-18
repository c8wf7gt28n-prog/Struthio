/* Clang lowers fixed-size structure assignments to these freestanding calls. */
#include <stddef.h>
void *memcpy(void *d,const void *s,size_t n){
    unsigned char *out=d;
    const unsigned char *in=s;
    for(size_t i=0;i<n;i++) out[i]=in[i];
    return d;
}
void *memset(void *d,int c,size_t n){
    unsigned char *out=d;
    for(size_t i=0;i<n;i++) out[i]=(unsigned char)c;
    return d;
}
