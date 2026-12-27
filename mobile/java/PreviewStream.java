package io.wintapo.tv;

import android.content.res.AssetManager;
import android.graphics.SurfaceTexture;
import android.os.Handler;
import android.os.Looper;
import android.view.Surface;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;

// Mobile-only adapter to the same package-private decoder as focus and TV.
// One job per displayed tile. The UI owns cancellation and all callbacks.
// The worker owns codec teardown and releases the Surface wrapper exactly once.
public final class PreviewStream implements Runnable {
    public interface Listener {
        void picture(int width,int height);
        void failed(int reason);
    }
    public static final int LIMIT=6;
    public static final int INTERRUPTED=1, UNSUPPORTED=2, BUSY=3;
    private static final ThreadPoolExecutor POOL=new ThreadPoolExecutor(
        LIMIT,LIMIT,15,TimeUnit.SECONDS,new LinkedBlockingQueue<>());
    static { POOL.allowCoreThreadTimeOut(true); }
    private static final Handler UI=new Handler(Looper.getMainLooper());
    private final VideoSink sink;
    private final Surface surface;
    private final String id,model;
    private final long ticket;
    private final AssetManager assets;
    private final int scene;
    private Listener listener;

    public PreviewStream(int slot,SurfaceTexture texture,String deviceId,String rawModel,
                         AssetManager assets,int scene,Listener listener) {
        this.id=deviceId;
        this.model=rawModel;
        this.assets=assets;
        this.scene=scene;
        this.listener=listener;
        surface=new Surface(texture);
        ticket=MainActivity.selectPreview(slot);
        sink=new VideoSink(surface,(w,h)->UI.post(()->{
            if(this.listener!=null) this.listener.picture(w,h);
        }),(data,mulaw)->{});
        POOL.execute(this);
    }
    public void cancel() {
        if(listener==null) return;
        listener=null;
        sink.stopped=true;
        if(ticket!=0) MainActivity.stopPreview(ticket);
        if(POOL.remove(this)) surface.release();
    }
    @Override public void run() {
        int result=INTERRUPTED;
        try(VideoSink target=sink) {
            if(target.stopped) return;
            if(ticket==0) result=BUSY;
            else if(scene>=0) result=MainActivity.demo(assets,target,scene);
            else result=MainActivity.watch(ticket,id,model,target,false);
            if(target.resourcesBusy) result=BUSY;
        } catch(RuntimeException unavailable) {
            result=UNSUPPORTED;
        } finally {
            if(ticket!=0) MainActivity.stopPreview(ticket);
            surface.release();
        }
        final int reason=result;
        UI.post(()->{
            if(listener!=null) listener.failed(reason==0?INTERRUPTED:reason);
        });
    }
}
