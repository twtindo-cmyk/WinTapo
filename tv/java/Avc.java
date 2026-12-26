package io.wintapo.tv;

import java.util.Arrays;

// Annex B camera access units. Retain only the two decoder parameter sets.
final class Avc {
    byte[] sps, pps;
    int width, height;

    private static int find(byte[] a, int i) {
        for (; i + 3 < a.length; i++)
            if (a[i]==0 && a[i+1]==0 && (a[i+2]==1 || (a[i+2]==0 && a[i+3]==1))) return i;
        return a.length;
    }

    static boolean isIdr(byte[] a) {
        if (a == null) return false;
        for (int i=find(a,0); i<a.length;) {
            int start=i+(a[i+2]==1 ? 3 : 4);
            if (start>=a.length) break;
            if ((a[start]&31)==5) return true;
            i=find(a,start+1);
        }
        return false;
    }

    boolean key(byte[] a) {
        boolean idr=false;
        for (int i=find(a,0); i<a.length;) {
            int start=i+(a[i+2]==1 ? 3 : 4);
            if (start>=a.length) break;
            int next=find(a,start+1);
            int type=a[start]&31;
            if (type==5) idr=true;
            if (type==7 || type==8) {
                if (next-start>8192) throw new IllegalArgumentException("CSD too large");
                byte[] data = new byte[4+next-start];
                data[3]=1;
                System.arraycopy(a,start,data,4,next-start);
                if (type==7) { dimensions(data); sps=data; }
                else pps=data;
            }
            i=next;
        }
        return idr && sps!=null && pps!=null;
    }

    private void dimensions(byte[] data) {
        Bits b=new Bits(data);
        int profile=b.read(8);
        b.read(16);
        b.ue();
        int chroma=1;
        switch(profile) {
            case 100: case 110: case 122: case 244: case 44: case 83:
            case 86: case 118: case 128: case 138: case 139: case 134: case 135:
                chroma=b.ue();
                if (chroma==3 && b.read(1)!=0) chroma=0;
                b.ue(); b.ue(); b.read(1);
                if (b.read(1)!=0) {
                    for (int i=0;i<(chroma==3?12:8);i++) {
                        if (b.read(1)==0) continue;
                        int last=8,next=8;
                        for(int k=0;k<(i<6?16:64);k++) {
                            if(next!=0) next=(last+b.se()+256)&255;
                            if(next!=0) last=next;
                        }
                    }
                }
        }
        b.ue();
        int order=b.ue();
        if(order==0) b.ue();
        if(order==1) {
            b.read(1); b.se(); b.se();
            int n=b.ue();
            if(n>255)throw new IllegalArgumentException();
            for(int i=0;i<n;i++) b.se();
        }
        b.ue(); b.read(1);
        int w=(1+b.ue())*16, h=(1+b.ue())*16;
        int field=2-b.read(1);
        h*=field;
        if(field==2) b.read(1);
        b.read(1);
        if(b.read(1)!=0) {
            w-=(b.ue()+b.ue())*((chroma==1||chroma==2)?2:1);
            h-=(b.ue()+b.ue())*field*(chroma==1?2:1);
        }
        if(w<16 || h<16 || w>4096 || h>2304) throw new IllegalArgumentException("Invalid size");
        width=w; height=h;
    }

    private static final class Bits {
        final byte[] bytes;
        int pos=0;
        Bits(byte[] a) {
            byte[] tmp=new byte[a.length];
            int count=0;
            for(int i=5;i<a.length;i++) {
                if(i>=7 && a[i]==3 && a[i-1]==0 && a[i-2]==0)continue;
                tmp[count++]=a[i];
            }
            bytes=Arrays.copyOf(tmp,count);
        }
        int read(int n) {
            if(pos+n>bytes.length*8) throw new IllegalArgumentException("Truncated SPS");
            int v=0;
            for(int i=0;i<n;i++,pos++) v=(v<<1)|((bytes[pos>>3]>>(7-(pos&7)))&1);
            return v;
        }
        int ue() {
            int n=0;
            while(read(1)==0) if(++n>22) throw new IllegalArgumentException();
            return (1<<n)-1+read(n);
        }
        int se(){ int x=ue(); return (x&1)==1?(x+1)/2:-(x/2); }
    }
}
