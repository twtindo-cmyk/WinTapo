package com.gantech.wintapo.mobile;

import java.util.HashSet;
import java.util.Set;

// Session-only state deliberately keyed by device ID. Reordering the cloud
// catalogue must never apply a pause to a different device.
final class WallState {
    static final int[] SIZES={1,2,4,6};
    final Set<String> paused=new HashSet<>();
    boolean pauseAll;
    int limit=6, size=6, first;

    static int capacity(int decoderLimit) {
        int supported=1;
        for(int n:SIZES) if(n<=decoderLimit) supported=n;
        return supported;
    }
    void setSize(int preference,int decoderLimit,int anchor,int total) {
        limit=capacity(decoderLimit);
        size=preference==1 || preference==2 || preference==4 || preference==6?
            Math.min(preference,limit):limit;
        first=Math.max(0,Math.min(anchor,total-1))/size*size;
    }
    int page() { return first/size; }
    int pages(int total) { return Math.max(1,(total+size-1)/size); }
    int shown(int total) { return Math.max(0,Math.min(size,total-first)); }
    void move(int step,int total) {
        first=Math.max(0,Math.min(page()+step,pages(total)-1))*size;
    }
    static int columns(int count,boolean wide,int widthDp,float scale) {
        if(count<=1) return 1;
        int ideal=wide && count>=5?3:(!wide && count==2?1:2);
        // Adapt to split-screen windows and enlarged text without changing
        // which cameras belong to this page.
        int minWidth=Math.round(142*Math.max(1f,Math.min(1.55f,scale)));
        return Math.max(1,Math.min(ideal,(widthDp+8)/(minWidth+8)));
    }
    boolean admit(String id,boolean foreground,boolean visible,boolean surface,boolean offline) {
        return foreground && visible && surface && !offline && !pauseAll && !paused.contains(id);
    }
    void toggle(String id) {
        if(!paused.remove(id)) paused.add(id);
    }
    void reset() {
        paused.clear();
        pauseAll=false;
        first=0;
    }
}
