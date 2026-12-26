package io.wintapo.tv;

import android.media.MediaCodec;
import android.media.MediaFormat;
import android.os.SystemClock;
import android.view.Surface;
import java.nio.ByteBuffer;
import java.io.IOException;

// MediaCodec writes directly to the TV's Surface. No RGBA frames cross JNI.
final class VideoSink implements AutoCloseable {
    private final Surface surface;
    private final Runnable firstPicture;
    private final MediaCodec.BufferInfo info=new MediaCodec.BufferInfo();
    private final Avc avc=new Avc();
    private MediaCodec codec;
    private long lastPicture=SystemClock.elapsedRealtime(), nextUs, previous=-1;
    private boolean showing;
    volatile boolean stopped;

    VideoSink(Surface surface, Runnable firstPicture) {
        this.surface=surface;
        this.firstPicture=firstPicture;
    }

    private void drain() {
        while (!stopped) {
            int i=codec.dequeueOutputBuffer(info,0);
            if(i==MediaCodec.INFO_TRY_AGAIN_LATER) return;
            if(i<0) continue;
            boolean render=info.size>0 && (info.flags&MediaCodec.BUFFER_FLAG_CODEC_CONFIG)==0;
            codec.releaseOutputBuffer(i,render);
            if(render) {
                lastPicture=SystemClock.elapsedRealtime();
                if(!showing) { showing=true; firstPicture.run(); }
            }
        }
    }

    // Called synchronously for each complete access unit on the Rust worker.
    public boolean onFrame(byte[] data,long pts) {
        if(stopped || !surface.isValid()) return false;
        try {
            if(SystemClock.elapsedRealtime()-lastPicture>18000) return false;
            if(codec==null) {
                if(!avc.key(data))return true;
                MediaFormat fmt=MediaFormat.createVideoFormat("video/avc",avc.width,avc.height);
                fmt.setByteBuffer("csd-0",ByteBuffer.wrap(avc.sps));
                fmt.setByteBuffer("csd-1",ByteBuffer.wrap(avc.pps));
                codec=MediaCodec.createDecoderByType("video/avc");
                codec.configure(fmt,surface,null,0);
                codec.start();
                nextUs=System.nanoTime()/1000;
            }
            long now=System.nanoTime()/1000;
            long delta=pts>=0 && previous>=0 ? (pts-previous)*1000/90 : 0;
            previous=pts;
            if(delta<0 || delta>200000 || Math.abs(nextUs-now)>175000) nextUs=now;
            else nextUs+=delta;
            if(nextUs>now) SystemClock.sleep((nextUs-now)/1000);
            drain();
            for(int retry=0;retry<12 && !stopped;retry++) {
                int i=codec.dequeueInputBuffer(10000);
                if(i<0) { drain(); continue; }
                ByteBuffer buf=codec.getInputBuffer(i);
                if(buf==null || buf.capacity()<data.length) return false;
                buf.clear();
                buf.put(data);
                codec.queueInputBuffer(i,0,data.length,nextUs,0);
                drain();
                return true;
            }
        } catch(IOException | RuntimeException ignored) {}
        return false;
    }

    @Override public void close() {
        stopped=true;
        if(codec!=null) {
            try { codec.stop(); } catch(RuntimeException ignored) {}
            try { codec.release(); } catch(RuntimeException ignored) {}
            codec=null;
        }
    }
}
