package io.wintapo.tv;

import static io.wintapo.tv.Screen.*;

public final class ScreenTest {
    public static void main(String[] args) {
        for(boolean phone:new boolean[]{true,false}) {
            if(CODE.parent(false,phone)!=FORM || VIDEO.parent(false,phone)!=LIST ||
                VIDEO.parent(true,phone)!=(phone?LIST:FORM) || LIST.parent(true,phone)!=(phone?FORM:null))
                throw new AssertionError("Incorrect back route");
        }
        for(Screen screen:Screen.values()) {
            if(screen!=CODE && screen!=VIDEO &&
                    (screen.parent(false,false)!=null || screen.parent(true,false)!=null))
                throw new AssertionError("System Back intercepted on "+screen);
            for(int mask=0;mask<8;mask++) {
                boolean foreground=(mask&1)!=0,paused=(mask&2)!=0,validSurface=(mask&4)!=0;
                if(screen.mayPlay(foreground,paused,validSurface)!=(screen==VIDEO && mask==5))
                    throw new AssertionError("Unexpected stream admission on "+screen+" / "+mask);
            }
        }
        System.out.println("Back routing and 40 screen, foreground, pause and surface combinations passed");
    }
}
