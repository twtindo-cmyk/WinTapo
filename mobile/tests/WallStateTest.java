package com.gantech.wintapo.mobile;

public final class WallStateTest {
    private static void check(boolean ok,String what) {
        if(!ok) throw new AssertionError(what);
    }
    public static void main(String[] args) {
        WallState s=new WallState();
        check(s.size==6 && s.first==0,"six-camera default");
        for(int n=1;n<=30;n++) {
            int limit=WallState.capacity(n);
            check(limit<=n && limit<=6,"decoder limit");
            for(int choice:WallState.SIZES) {
                for(int total:new int[]{0,1,2,3,4,5,6,7,8,12,13,1007}) {
                    for(int anchor:new int[]{-1,0,1,5,6,total-1,total,total+1}) {
                        s.setSize(choice,n,anchor,total);
                        check(s.size<=limit && s.size<=choice,"page too large");
                        check(s.first>=0 && s.page()<s.pages(total),"selection out of range");
                        check(s.shown(total)<=s.size && s.shown(total)+s.first<=total,"bounds");
                        if(anchor>=0 && anchor<total) check(s.first<=anchor && anchor<s.first+s.shown(total),"lost selection");
                        s.move(10000,total);
                        check(s.page()==s.pages(total)-1,"last page");
                        s.move(-10000,total);
                        check(s.first==0,"first page");
                    }
                }
            }
        }
        for(int mask=0;mask<64;mask++) {
            s.reset();
            if((mask&16)!=0) s.toggle("one");
            s.pauseAll=(mask&32)!=0;
            boolean active=s.admit("one",(mask&1)!=0,(mask&2)!=0,(mask&4)!=0,(mask&8)!=0);
            check(active==(mask==7),"foreground, visibility, surface, offline, local and global pause");
        }
        s.reset();
        s.toggle("one"); s.pauseAll=true; s.pauseAll=false;
        check(!s.admit("one",true,true,true,false) && s.admit("two",true,true,true,false),"isolated pause");
        s.toggle("one");
        check(s.admit("one",true,true,true,false),"resume");
        check(WallState.columns(6,false,368,1)==2,"portrait");
        check(WallState.columns(6,true,580,1)==3,"landscape");
        check(WallState.columns(6,true,580,2)==2,"large text");
        check(WallState.columns(6,false,290,1.5f)==1,"narrow window");
        check(WallState.columns(2,false,368,1)==1,"two large tiles");
        System.out.println("Phone paging, 64 admission combinations, independent pauses, rotation and text scaling passed");
    }
}
