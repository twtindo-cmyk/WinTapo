package io.wintapo.tv;

// Local camera view shared by TextureView thumbnails and the single SurfaceView.
// Keep the source centre in normalised units across rotations and never allow
// a pan to expose blank space at the edge of the decoded frame.
public final class VideoZoom {
    private float scale=1f, centreX=.5f, centreY=.5f;
    private float baseW=1f,baseH=1f,viewW=1f,viewH=1f;

    public void size(int frameWidth,int frameHeight,int viewportWidth,int viewportHeight) {
        if(frameWidth<1 || frameHeight<1 || viewportWidth<1 || viewportHeight<1) return;
        baseW=frameWidth;
        baseH=frameHeight;
        viewW=viewportWidth;
        viewH=viewportHeight;
        limit();
    }
    public float scale() { return scale; }
    public boolean active() { return scale>1f; }
    public int percent() { return Math.round(scale*100); }
    public float x() { return (.5f-centreX)*baseW*scale; }
    public float y() { return (.5f-centreY)*baseH*scale; }

    public void reset() {
        scale=1f;
        centreX=centreY=.5f;
    }
    public void step(int direction) {
        float target=(Math.round(scale*10)+direction)/10f;
        set(target,viewW*.5f,viewH*.5f);
    }
    public void set(float next,float anchorX,float anchorY) {
        if(!Float.isFinite(next) || !Float.isFinite(anchorX) || !Float.isFinite(anchorY)) return;
        next=Math.min(4f,Math.max(1f,next));
        if(next==1f) { reset(); return; }
        float change=1f/scale-1f/next;
        centreX+=(anchorX-viewW*.5f)*change/baseW;
        centreY+=(anchorY-viewH*.5f)*change/baseH;
        scale=next;
        limit();
    }
    public void pan(float dx,float dy) {
        if(!Float.isFinite(dx) || !Float.isFinite(dy)) return;
        centreX-=dx/(baseW*scale);
        centreY-=dy/(baseH*scale);
        limit();
    }
    private void limit() {
        float halfX=Math.min(.5f,viewW/(2f*baseW*scale));
        float halfY=Math.min(.5f,viewH/(2f*baseH*scale));
        centreX=Math.min(1f-halfX,Math.max(halfX,centreX));
        centreY=Math.min(1f-halfY,Math.max(halfY,centreY));
    }
}
