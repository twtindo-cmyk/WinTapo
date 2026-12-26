package io.wintapo.tv;

// JVM-only JNI test. This class is never compiled into the Android package.
public class MainActivity {
    static { System.loadLibrary("wintapo_tv"); }
    private static native String request(int op,String arg,String secret);
    private static native long selectStream(int active);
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
        System.out.println("JNI session handling, rapid switching and cancellation passed");
    }
}
