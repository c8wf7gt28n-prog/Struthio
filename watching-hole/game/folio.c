#include "folio.h"
#include "game.h"
#include "kas.h"
void folio(uint8_t *dest,int id,int left,int top,int width,int mirror){
    if((unsigned)id>=INK_SIZE/KAS_FB_BYTES)id=0;
    if(width>800)width=800;
    if(width<1)width=1;
    if(left<0)left=0;
    if(top<0)top=0;
    if(left+width>800)left=800-width;
    if(top+(width*3+4)/5>480)top=480-(width*3+4)/5;
    const uint8_t *src=plates_buf()+KAS_FB_BYTES*id;
    if(width==800 && !mirror){
        for(int i=0;i<KAS_FB_BYTES;i++)dest[i]=src[i];
        return;
    }
    /* Precompute the horizontal ray table once per frame. Centre samples
       and use integer pixel replication to keep ink edges clean on zoom. */
    unsigned char col[800],mask[800];
    for(int x=0;x<800;x++){
        int u=left+((2*(mirror?799-x:x)+1)*width)/1600;
        col[x]=(unsigned char)(u>>3);
        mask[x]=(unsigned char)(128u>>(u&7));
    }
    for(int y=0;y<480;y++){
        const uint8_t *row=src+100*(top+((2*y+1)*width)/1600);
        for(int x=0;x<800;x+=8){
            unsigned bits=0;
            for(int k=0;k<8;k++)bits=bits*2+!!(row[col[x+k]]&mask[x+k]);
            *dest++=(uint8_t)bits;
        }
    }
}
