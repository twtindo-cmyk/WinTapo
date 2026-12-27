package io.wintapo.tv;

// JVM-only JNI test. This class is never compiled into the Android package.
public class MainActivity {
    static { System.loadLibrary("wintapo_tv"); }
    private static native String request(int op,String arg,String secret);
    private static native long selectStream(int active);
    private static native long selectPreview(int slot);
    private static native void stopPreview(long stream);
    private static native int watch(long stream,String id,String model,Object sink,boolean hd);
    private static native void listen(long stream);

    public static void main(String[] args) {
        if(!request(4,"","{}").contains("session")) throw new AssertionError();
        if(!request(0,"","").contains("out")) throw new AssertionError();
        if(!request(5,"","").contains("session")) throw new AssertionError();
        long previous=selectStream(1);
        listen(previous);
        long latest=selectStream(1);
        listen(latest);
        listen(0);
        if(previous==latest || watch(previous,"","",null,false)!=0) throw new AssertionError();
        selectStream(0);
        if(watch(latest,"","",null,true)!=0) throw new AssertionError();
        if(selectPreview(-1)!=0 || selectPreview(6)!=0) throw new AssertionError();
        long[] grid=new long[6];
        for(int i=0;i<6;i++) grid[i]=selectPreview(i);
        // No signed-in account. A valid ticket returns the session error
        // before any request. A cancelled or stale ticket returns zero.
        for(long ticket:grid) if(ticket==0 || watch(ticket,"","",null,false)!=1) throw new AssertionError();
        long replacement=selectPreview(2);
        stopPreview(grid[2]);
        if(watch(grid[2],"","",null,false)!=0 || watch(replacement,"","",null,false)!=1) throw new AssertionError();
        stopPreview(grid[3]);
        if(watch(grid[3],"","",null,false)!=0 || watch(grid[4],"","",null,false)!=1) throw new AssertionError();
        long focus=selectStream(1);
        if(selectPreview(1)!=0 || watch(replacement,"","",null,false)!=0) throw new AssertionError();
        for(long ticket:grid) if(watch(ticket,"","",null,false)!=0) throw new AssertionError();
        stopPreview(focus);
        if(watch(focus,"","",null,true)!=1) throw new AssertionError();
        selectStream(0);
        System.out.println("JNI session handling, six previews, stale callbacks, focus and cancellation passed");
    }
}
