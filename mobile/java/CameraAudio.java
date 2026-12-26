package com.gantech.wintapo.mobile;

import android.media.AudioAttributes;
import android.media.AudioFormat;
import android.media.AudioTrack;

// Called on the stream worker. A slow output device cannot stall the decoder.
// close() also gates any final callback that arrives after muting or switching.
final class CameraAudio {
    private AudioTrack speaker;
    private int currentRate;
    private boolean enabled,heard;
    private short[] samples=new short[0];

    synchronized void enable() { enabled=true; }
    synchronized boolean hasSamples() { return heard; }

    synchronized boolean play(byte[] encoded,boolean mulaw) {
        if(!enabled) return true;
        int rate=mulaw?16000:8000;
        try {
            if(speaker==null || currentRate!=rate) {
                release();
                int min=AudioTrack.getMinBufferSize(rate,AudioFormat.CHANNEL_OUT_MONO,AudioFormat.ENCODING_PCM_16BIT);
                if(min<=0) throw new IllegalStateException();
                speaker=new AudioTrack.Builder()
                    .setAudioAttributes(new AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_MEDIA)
                        .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH).build())
                    .setAudioFormat(new AudioFormat.Builder()
                        .setSampleRate(rate)
                        .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                        .setEncoding(AudioFormat.ENCODING_PCM_16BIT).build())
                    .setBufferSizeInBytes(Math.max(min,rate/2))
                    .setTransferMode(AudioTrack.MODE_STREAM).build();
                currentRate=rate;
                speaker.play();
            }
            int n=Math.min(encoded.length,rate/4);
            if(samples.length<n) samples=new short[n];
            for(int i=0;i<n;i++) samples[i]=PlaybackMath.decode(encoded[encoded.length-n+i],mulaw);
            int wrote=speaker.write(samples,0,n,AudioTrack.WRITE_NON_BLOCKING);
            if(wrote<0) throw new IllegalStateException();
            if(wrote>0) heard=true;
            return true;
        } catch(RuntimeException failure) {
            close();
            return false;
        }
    }

    private void release() {
        if(speaker==null) return;
        try { speaker.pause(); speaker.flush(); } catch(RuntimeException ignored) {}
        speaker.release();
        speaker=null;
    }

    synchronized void close() {
        enabled=false;
        heard=false;
        release();
        samples=new short[0];
    }
}
