package com.gantech.wintapo.mobile;

import java.util.Arrays;

public final class PlaybackTest {
    private static void assertSize(int[] size,int width,int height) {
        if(size[0]!=width || size[1]!=height) throw new AssertionError(Arrays.toString(size));
    }
    private static void assertPcm(int encoded,boolean mulaw,int expected) {
        if(PlaybackMath.decode((byte)encoded,mulaw)!=expected) throw new AssertionError(encoded);
    }
    public static void main(String[] args) {
        assertSize(PlaybackMath.fit(1280,2600,1920,1080),1280,720);
        assertSize(PlaybackMath.fit(2600,1080,640,360),1920,1080);
        assertSize(PlaybackMath.fit(1440,2600,1280,960),1440,1080);
        assertSize(PlaybackMath.fit(1024,768,1280,720),1024,576);
        assertPcm(255,true,0); assertPcm(127,true,0);
        assertPcm(0,true,-32124); assertPcm(128,true,32124);
        assertPcm(0xd5,false,8); assertPcm(0x55,false,-8);
        assertPcm(0xaa,false,32256); assertPcm(0x2a,false,-32256);
        for(int n=0;n<128;n++) for(boolean mu:new boolean[]{true,false}) {
            if(PlaybackMath.decode((byte)n,mu)!=-PlaybackMath.decode((byte)(n+128),mu))
                throw new AssertionError("inconsistent G.711 sign");
        }
        System.out.println("Phone portrait, landscape, 4:3, 16:9 and G.711 audio samples passed");
    }
}
