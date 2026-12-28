package io.wintapo.tv;

public final class VideoZoomTest {
    static void near(float value,float expected) {
        if(!Float.isFinite(value) || Math.abs(value-expected)>.01f)
            throw new AssertionError("Expected "+expected+", received "+value);
    }
    public static void main(String[] args) {
        VideoZoom zoom=new VideoZoom();
        zoom.size(640,360,640,360);
        for(int n=1;n<=50;n++) {
            zoom.step(1);
            near(zoom.percent(),Math.min(400,100+10*n));
        }
        for(int n=0;n<50;n++) zoom.step(-1);
        near(zoom.scale(),1);
        zoom.set(2f,480,90);
        near(zoom.x(),-160);
        near(zoom.y(),90);
        zoom.pan(160,-90);
        near(zoom.x(),0);
        near(zoom.y(),0);
        zoom.pan(-2000,2000);
        near(zoom.x(),-320);
        near(zoom.y(),180);
        zoom.size(360,203,360,850);
        near(zoom.x(),-180);
        near(zoom.y(),0);
        zoom.set(Float.NaN,10,10);
        near(zoom.percent(),200);
        zoom.pan(Float.NaN,Float.POSITIVE_INFINITY);
        near(zoom.x(),-180);
        zoom.reset();
        near(zoom.x(),0);
        near(zoom.y(),0);
        for(int n=0;n<1000;n++) {
            zoom.size(180,101,180,101);
            zoom.set(.2f+(n%80)*.073f,n%177,n%101);
            zoom.pan((n%30-15)*32f,(n%44-22)*7f);
            if(Math.abs(zoom.x())>90*(zoom.scale()-1)+.01f ||
               Math.abs(zoom.y())>50.5f*(zoom.scale()-1)+.01f) throw new AssertionError("outside frame");
        }
        System.out.println("Digital zoom anchor, 10 percent steps, rotation, reset and 1000 pan limits passed");
    }
}
