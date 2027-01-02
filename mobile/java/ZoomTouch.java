package com.gantech.wintapo.mobile;

import android.view.MotionEvent;
import android.view.View;
import android.view.ViewConfiguration;
import android.view.ViewParent;
import io.wintapo.tv.VideoZoom;
import java.util.function.BooleanSupplier;

// Leave normal taps, long presses and scrolling to Android. Take ownership
// only for a pinch or a one-finger drag on a magnified image.
final class ZoomTouch implements View.OnTouchListener {
    private final VideoZoom zoom;
    private final BooleanSupplier ready;
    private final Runnable render;
    private final int slop;
    private float firstX,firstY,prevX,prevY;
    private float initialSpan,initialScale,anchorX,anchorY;
    private boolean consumed,pan;

    ZoomTouch(View target,VideoZoom zoom,BooleanSupplier ready,Runnable render) {
        this.zoom=zoom;
        this.ready=ready;
        this.render=render;
        slop=ViewConfiguration.get(target.getContext()).getScaledTouchSlop();
    }
    private static float span(MotionEvent event) {
        return (float)Math.hypot(event.getX(0)-event.getX(1),event.getY(0)-event.getY(1));
    }
    private void pinch(MotionEvent event) {
        if(!ready.getAsBoolean() || event.getPointerCount()!=2) return;
        float distance=span(event);
        float x=(event.getX(0)+event.getX(1))*.5f;
        float y=(event.getY(0)+event.getY(1))*.5f;
        // A tile may be narrower than the system's minimum scaling span.
        // Use a local baseline so even a short pinch has the same ratio.
        if(initialSpan<=0f) {
            if(distance<slop) return;
            initialSpan=distance;
            initialScale=zoom.scale();
        } else {
            zoom.set(initialScale*distance/initialSpan,anchorX,anchorY);
            zoom.pan(x-anchorX,y-anchorY);
            render.run();
        }
        anchorX=x;
        anchorY=y;
    }
    private static void blockScroll(View view,boolean block) {
        ViewParent parent=view.getParent();
        if(parent!=null) parent.requestDisallowInterceptTouchEvent(block);
    }
    private void consume(View view,MotionEvent event) {
        if(consumed) return;
        consumed=true;
        blockScroll(view,true);
        // Cancel Android's pending click and long-click. A two-finger gesture
        // must never open a tile, toggle playback or start a rearrangement.
        MotionEvent cancel=MotionEvent.obtain(event);
        cancel.setAction(MotionEvent.ACTION_CANCEL);
        view.onTouchEvent(cancel);
        cancel.recycle();
    }
    @Override public boolean onTouch(View view,MotionEvent event) {
        int action=event.getActionMasked();
        if(action==MotionEvent.ACTION_DOWN) {
            consumed=pan=false;
            initialSpan=0f;
            firstX=prevX=event.getX();
            firstY=prevY=event.getY();
            if(ready.getAsBoolean() && zoom.active()) blockScroll(view,true);
        }
        if(action==MotionEvent.ACTION_MOVE && !consumed && event.getPointerCount()==1 &&
            Math.hypot(event.getX()-firstX,event.getY()-firstY)>slop) view.cancelLongPress();
        if(action==MotionEvent.ACTION_POINTER_DOWN) {
            pan=false;
            consume(view,event);
            initialSpan=0f;
            pinch(event);
        } else if(action==MotionEvent.ACTION_MOVE && event.getPointerCount()==2 && consumed) {
            pinch(event);
        } else if(action==MotionEvent.ACTION_POINTER_UP) {
            initialSpan=0f;
            if(zoom.active() && zoom.scale()<1.035f) { zoom.reset(); render.run(); }
            // Continue to pan with the finger left on-screen without
            // requiring the user to lift both hands between gestures.
            if(event.getPointerCount()==2 && zoom.active()) {
                int remaining=1-event.getActionIndex();
                prevX=event.getX(remaining);
                prevY=event.getY(remaining);
                pan=true;
            }
        }
        if(action==MotionEvent.ACTION_MOVE && event.getPointerCount()==1 && ready.getAsBoolean() && zoom.active()) {
            float x=event.getX(),y=event.getY();
            if(!consumed && Math.hypot(x-firstX,y-firstY)>slop) {
                consume(view,event);
                pan=true;
            }
            if(pan) {
                zoom.pan(x-prevX,y-prevY);
                render.run();
            }
            prevX=x;
            prevY=y;
        }
        boolean handled=consumed;
        if(action==MotionEvent.ACTION_UP || action==MotionEvent.ACTION_CANCEL) {
            blockScroll(view,false);
            consumed=pan=false;
        }
        return handled;
    }
}
