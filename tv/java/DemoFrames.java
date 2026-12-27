package io.wintapo.tv;

import java.io.DataInputStream;
import java.io.IOException;

// The synthetic pack consists of six closed GOPs. A phone tile and its focus
// view must show the same scene. Keep just one small GOP per phone worker.
final class DemoFrames {
    static byte[][] scene(DataInputStream input,int index) throws IOException {
        int offset=(index%6)*30;
        byte[][] out=new byte[30][];
        for(int i=0;i<offset+out.length;i++) {
            int length=Integer.reverseBytes(input.readInt());
            if(length<1 || length>1048576) throw new IOException("Invalid demo sample");
            if(i<offset) {
                while(length>0) {
                    int skipped=input.skipBytes(length);
                    if(skipped==0) { input.readByte(); skipped=1; }
                    length-=skipped;
                }
            } else {
                byte[] frame=new byte[length];
                input.readFully(frame);
                out[i-offset]=frame;
            }
        }
        return out;
    }
}
