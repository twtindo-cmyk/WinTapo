package io.wintapo.tv;

import android.media.MediaCodec;
import android.media.MediaFormat;
import android.media.MediaMuxer;
import android.os.SystemClock;
import android.view.Surface;
import java.io.File;
import java.io.IOException;
import java.nio.ByteBuffer;

// MediaCodec writes directly to the display Surface. No RGBA frames cross JNI.
final class VideoSink implements AutoCloseable {
    interface Picture { void ready(int width,int height); }
    interface Audio { void play(byte[] encoded,boolean mulaw); }
    private final Surface surface;
    private final Picture firstPicture;
    private final Audio audio;
    private final MediaCodec.BufferInfo info=new MediaCodec.BufferInfo();
    private final MediaCodec.BufferInfo recInfo=new MediaCodec.BufferInfo();
    private final Object recLock=new Object();
    private final Avc avc=new Avc();
    private MediaCodec codec;
    private MediaMuxer muxer;
    private File recFile;
    private int recTrack=-1;
    private boolean recWaitingIdr,recStarted;
    private long recStartUs=-1,lastRecUs=-1,recStartMs;
    private long lastPicture=SystemClock.elapsedRealtime(), nextUs, previous=-1;
    private boolean showing;
    volatile boolean stopped;
    boolean resourcesBusy;

    VideoSink(Surface surface, Picture firstPicture, Audio audio) {
        this.surface=surface;
        this.firstPicture=firstPicture;
        this.audio=audio;
    }

    public void onAudio(byte[] encoded,boolean mulaw) {
        if(!stopped) audio.play(encoded,mulaw);
    }

    boolean startRecording(File target) {
        synchronized(recLock) {
            if(stopped) return false;
            abortRecordingLocked();
            try {
                if(target.exists()) target.delete();
                muxer=new MediaMuxer(target.getAbsolutePath(),MediaMuxer.OutputFormat.MUXER_OUTPUT_MPEG_4);
                recFile=target;
                recTrack=-1;
                recWaitingIdr=true;
                recStarted=false;
                recStartUs=-1;
                lastRecUs=-1;
                recStartMs=SystemClock.elapsedRealtime();
                return true;
            } catch(IOException | RuntimeException ignored) {
                abortRecordingLocked();
                return false;
            }
        }
    }

    boolean isRecording() {
        synchronized(recLock) { return muxer!=null; }
    }

    long recordingElapsedMs() {
        synchronized(recLock) {
            return muxer==null?0:Math.max(0,SystemClock.elapsedRealtime()-recStartMs);
        }
    }

    File stopRecording() {
        synchronized(recLock) {
            if(muxer==null) return null;
            MediaMuxer m=muxer;
            File f=recFile;
            boolean ok=recStarted;
            muxer=null;
            recFile=null;
            recTrack=-1;
            recWaitingIdr=false;
            recStarted=false;
            if(ok) {
                try { m.stop(); } catch(RuntimeException ignored) { ok=false; }
            }
            try { m.release(); } catch(RuntimeException ignored) {}
            if(ok && f!=null && f.exists() && f.length()>0) return f;
            if(f!=null) f.delete();
            return null;
        }
    }

    private void abortRecordingLocked() {
        if(muxer!=null) {
            MediaMuxer m=muxer;
            File f=recFile;
            boolean started=recStarted;
            muxer=null;
            recFile=null;
            recTrack=-1;
            recWaitingIdr=false;
            recStarted=false;
            if(started) {
                try { m.stop(); } catch(RuntimeException ignored) {}
            }
            try { m.release(); } catch(RuntimeException ignored) {}
            if(f!=null) f.delete();
        }
    }

    private void recordFrame(byte[] data, long nowUs) {
        synchronized(recLock) {
            if(muxer==null) return;
            try {
                boolean idr=Avc.isIdr(data);
                if(recWaitingIdr) {
                    if(!idr) return;
                    avc.key(data);
                    if(avc.sps==null || avc.pps==null) return;
                    MediaFormat fmt=MediaFormat.createVideoFormat("video/avc",avc.width,avc.height);
                    fmt.setByteBuffer("csd-0",ByteBuffer.wrap(avc.sps));
                    fmt.setByteBuffer("csd-1",ByteBuffer.wrap(avc.pps));
                    recTrack=muxer.addTrack(fmt);
                    muxer.start();
                    recStarted=true;
                    recWaitingIdr=false;
                    recStartUs=nowUs;
                    lastRecUs=-1;
                }
                long ptsUs=Math.max(lastRecUs+1,nowUs-recStartUs);
                lastRecUs=ptsUs;
                recInfo.set(0,data.length,ptsUs,idr?MediaCodec.BUFFER_FLAG_KEY_FRAME:0);
                muxer.writeSampleData(recTrack,ByteBuffer.wrap(data),recInfo);
            } catch(RuntimeException ignored) {
                abortRecordingLocked();
            }
        }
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
                if(!showing) { showing=true; firstPicture.ready(avc.width,avc.height); }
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
            recordFrame(data,nextUs);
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
        } catch(MediaCodec.CodecException problem) {
            resourcesBusy=problem.getErrorCode()==MediaCodec.CodecException.ERROR_INSUFFICIENT_RESOURCE
                || problem.getErrorCode()==MediaCodec.CodecException.ERROR_RECLAIMED;
        } catch(IOException | RuntimeException ignored) {}
        return false;
    }

    @Override public void close() {
        stopped=true;
        synchronized(recLock) { abortRecordingLocked(); }
        if(codec!=null) {
            try { codec.stop(); } catch(RuntimeException ignored) {}
            try { codec.release(); } catch(RuntimeException ignored) {}
            codec=null;
        }
    }
}
