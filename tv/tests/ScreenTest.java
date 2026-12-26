package io.wintapo.tv;

import static io.wintapo.tv.Screen.*;

public final class ScreenTest {
    public static void main(String[] args) {
        if(CODE.parent(false)!=FORM || VIDEO.parent(true)!=FORM || VIDEO.parent(false)!=LIST)
            throw new AssertionError("Incorrect back route");
        for(Screen screen:Screen.values()) {
            if(screen!=CODE && screen!=VIDEO &&
                    (screen.parent(false)!=null || screen.parent(true)!=null))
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
