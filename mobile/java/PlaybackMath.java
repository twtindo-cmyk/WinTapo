package com.gantech.wintapo.mobile;

// Android-independent calculations shared with the offline verification suite.
final class PlaybackMath {
    static int[] fit(int width,int height,int cameraWidth,int cameraHeight) {
        double ratio=Math.min((double)width/cameraWidth,(double)height/cameraHeight);
        return new int[]{Math.max(1,(int)Math.round(ratio*cameraWidth)),
            Math.max(1,(int)Math.round(ratio*cameraHeight))};
    }

    // G.711 mu-law or A-law to signed 16-bit PCM.
    static short decode(byte sample,boolean mulaw) {
        int code=(sample&255)^(mulaw?255:85);
        int exponent=(code>>4)&7;
        int mantissa=code&15;
        if(mulaw) {
            int magnitude=(((mantissa<<3)+132)<<exponent)-132;
            return (short)((code&128)!=0?-magnitude:magnitude);
        }
        int magnitude=exponent==0?(mantissa<<4)+8:((mantissa<<4)+264)<<(exponent-1);
        return (short)((code&128)!=0?magnitude:-magnitude);
    }
}
