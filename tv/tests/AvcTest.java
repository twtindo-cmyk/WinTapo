package io.wintapo.tv;

import java.io.DataInputStream;
import java.io.FileInputStream;
import java.util.Arrays;

public class AvcTest {
    public static void main(String[] args) throws Exception {
        check(args[0],640,360);
        check(args[1],1920,1080);
        byte[] first=null;
        for(int i=0;i<7;i++) {
            try(DataInputStream input=new DataInputStream(new FileInputStream(args[0]))) {
                byte[][] frames=DemoFrames.scene(input,i);
                if(frames.length!=30 || !new Avc().key(frames[0])) throw new AssertionError("bad scene");
                if(i==0) first=frames[0];
                else if((i==6)!=Arrays.equals(first,frames[0])) throw new AssertionError("incorrect demo selection");
            }
        }
        try {
            new Avc().key(new byte[] {0,0,1,103,1});
            throw new AssertionError("truncated SPS accepted");
        } catch(IllegalArgumentException expected) {}
    }
    static void check(String path,int width,int height) throws Exception {
        try (DataInputStream in = new DataInputStream(new FileInputStream(path))) {
            int frames=0,keys=0;
            Avc a=new Avc();
            while(in.available()!=0) {
                byte[] d=new byte[Integer.reverseBytes(in.readInt())];
                in.readFully(d);
                if(a.key(d)) {
                    if(a.width!=width||a.height!=height) throw new AssertionError(a.width+"x"+a.height);
                    keys++;
                }
                frames++;
            }
            if(keys<6||frames!=180) throw new AssertionError("missing samples");
            System.out.println(width+"x"+height+" "+frames+" frames, "+keys+" key frames");
        }
        if(!Avc.isIdr(new byte[]{0,0,0,1,0x65,1})) throw new AssertionError("IDR not detected");
        if(Avc.isIdr(new byte[]{0,0,0,1,0x61,1})) throw new AssertionError("P-frame marked as IDR");
        if(Avc.isIdr(null)) throw new AssertionError("null marked as IDR");
    }
}
