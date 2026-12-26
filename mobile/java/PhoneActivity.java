package com.gantech.wintapo.mobile;

import android.graphics.Insets;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;
import android.window.OnBackInvokedCallback;
import android.window.OnBackInvokedDispatcher;
import io.wintapo.tv.MainActivity;

// A touch-first launcher. Authentication, stream cancellation and capture use
// the same code as TV, with a separate app sandbox and a separate signing key.
public final class PhoneActivity extends MainActivity {
    private final CameraAudio audio=new CameraAudio();
    private final Handler ui=new Handler(Looper.getMainLooper());
    private TextView sound,quality;
    private int picWidth=16,picHeight=9;
    private FrameLayout viewport;
    private BackHandler back;
    private boolean listening;
    private final Runnable noAudio=()->{
        if(listening && !audio.hasSamples()) audioUnavailable();
    };

    @Override protected boolean phone() { return true; }

    @Override protected void display(View root,boolean detail) {
        getWindow().setDecorFitsSystemWindows(false);
        FrameLayout safe=new FrameLayout(this);
        safe.setBackgroundColor(BG);
        safe.setOnApplyWindowInsetsListener((v,insets)->{
            Insets i=insets.getInsets(WindowInsets.Type.systemBars() |
                WindowInsets.Type.displayCutout() | WindowInsets.Type.ime());
            v.setPadding(i.left,i.top,i.right,i.bottom);
            return insets;
        });
        if(!(root instanceof FrameLayout)) {
            viewport=null;
            sound=quality=null;
        }
        safe.addView(root,new FrameLayout.LayoutParams(-1,-1));
        setContentView(safe);
        safe.requestApplyInsets();
        WindowInsetsController bars=getWindow().getInsetsController();
        if(bars!=null) {
            bars.setSystemBarsAppearance(0,WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS |
                WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS);
            bars.hide(WindowInsets.Type.ime());
        }
        // On Android 16 the legacy onBackPressed callback is no longer enough.
        if(Build.VERSION.SDK_INT>=33) {
            if(back==null) back=new BackHandler();
            back.setDetail(detail);
        }
    }

    private final class BackHandler {
        final OnBackInvokedCallback callback=PhoneActivity.this::backToParent;
        boolean registered;
        void setDetail(boolean detail) {
            if(detail==registered) return;
            OnBackInvokedDispatcher d=getOnBackInvokedDispatcher();
            if(detail) d.registerOnBackInvokedCallback(OnBackInvokedDispatcher.PRIORITY_DEFAULT,callback);
            else d.unregisterOnBackInvokedCallback(callback);
            registered=detail;
        }
    }

    private void row(TextView... buttons) {
        LinearLayout row=box(true);
        for(TextView button:buttons) {
            button.setMinWidth(0);
            button.setMaxLines(1);
            button.setPadding(dp(4),dp(6),dp(4),dp(6));
            button.setAutoSizeTextTypeUniformWithConfiguration(10,14,1,TypedValue.COMPLEX_UNIT_SP);
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,dp(48),1);
            lp.setMargins(dp(2),dp(3),dp(2),dp(3));
            row.addView(button,lp);
        }
        osdBar.addView(row,new LinearLayout.LayoutParams(-1,-2));
    }

    @Override protected void addControls(FrameLayout frame,TextView shot,TextView backBtn) {
        viewport=frame;
        picWidth=16;
        picHeight=9;
        frame.setOnClickListener(v->tapVideo());
        frame.setContentDescription(t("Show or hide playback controls","Tampilkan atau sembunyikan kontrol"));
        frame.addOnLayoutChangeListener((v,l,t,r,b,ol,ot,or,ob)->{
            if(v==viewport) fitVideo();
        });
        osdBar.setOrientation(LinearLayout.VERTICAL);
        osdBar.setPadding(dp(6),dp(5),dp(6),dp(5));
        osdBar.setBackground(pillBg(0xf2141c1a,26,OUTLINE,1));
        shot.setText(t("Photo","Foto"));
        shot.setContentDescription(t("Save screenshot","Simpan tangkapan layar"));
        prevBtn.setText(t("Previous","Sebelum"));
        nextBtn.setText(t("Next","Berikut"));
        sound=pillButton("",false,v->toggleSound());
        sound.setVisibility(offlineDemo?View.GONE:View.VISIBLE);
        quality=pillButton("SD",false,v->{
            changeQuality();
            qualityLabel();
        });
        quality.setVisibility(offlineDemo?View.GONE:View.VISIBLE);
        qualityLabel();
        soundLabel();
        row(pauseBtn,sound,shot,recordBtn);
        row(prevBtn,quality,nextBtn,backBtn);
        FrameLayout.LayoutParams p=new FrameLayout.LayoutParams(-1,-2,Gravity.BOTTOM|Gravity.CENTER_HORIZONTAL);
        p.setMargins(dp(8),0,dp(8),dp(8));
        frame.addView(osdBar,p);
    }

    private void qualityLabel() {
        quality.setText(hd?"HD":"SD");
        quality.setContentDescription(t("Switch to ","Ganti ke ")+(hd?"SD":"HD"));
        quality.setTextColor(hd?ON_MINT_CONT:FG);
        quality.setBackground(pillBg(hd?MINT_CONT:SURF_MED,24,hd?MINT_CONT:OUTLINE,1));
    }

    @Override protected void onPicture(int w,int h) {
        picWidth=w;
        picHeight=h;
        fitVideo();
    }

    private void fitVideo() {
        if(viewport==null || video==null) return;
        int w=viewport.getWidth(),h=viewport.getHeight();
        if(w==0 || h==0) return;
        int[] size=PlaybackMath.fit(w,h,picWidth,picHeight);
        FrameLayout.LayoutParams p=(FrameLayout.LayoutParams)video.getLayoutParams();
        if(p.width!=size[0] || p.height!=size[1]) {
            p.width=size[0];
            p.height=size[1];
            video.setLayoutParams(p);
        }
        // Keep touch targets together in landscape and on wide screens.
        FrameLayout.LayoutParams bar=(FrameLayout.LayoutParams)osdBar.getLayoutParams();
        int width=Math.min(dp(520),w-dp(16));
        if(width>0 && bar.width!=width) {
            bar.width=width;
            osdBar.setLayoutParams(bar);
        }
    }

    private void soundLabel() {
        if(sound==null) return;
        sound.setText(listening?t("Mute","Bisukan"):t("Listen","Dengar"));
        sound.setTextColor(listening?ON_MINT_CONT:FG);
        sound.setBackground(pillBg(listening?MINT_CONT:SURF_MED,24,listening?MINT_CONT:OUTLINE,1));
    }

    private void toggleSound() {
        if(!playingReady) {
            Toast.makeText(this,t("Wait for live video first.","Tunggu video tampil dulu."),Toast.LENGTH_SHORT).show();
            return;
        }
        if(listening) {
            listenToCamera(false);
            stopSound();
        } else {
            audio.enable();
            listening=true;
            soundLabel();
            listenToCamera(true);
            ui.postDelayed(noAudio,5000);
        }
        showOsd(false,true);
    }

    private void audioUnavailable() {
        listenToCamera(false);
        stopSound();
        Toast.makeText(this,t("Camera audio unavailable.","Suara kamera tidak tersedia."),Toast.LENGTH_SHORT).show();
    }

    @Override protected void onSound(byte[] data,boolean mulaw) {
        if(!audio.play(data,mulaw)) ui.post(noAudio);
    }

    @Override protected void stopSound() {
        ui.removeCallbacks(noAudio);
        audio.close();
        listening=false;
        soundLabel();
    }

    @Override protected void onDestroy() {
        if(Build.VERSION.SDK_INT>=33 && back!=null) back.setDetail(false);
        super.onDestroy();
        ui.removeCallbacksAndMessages(null);
    }
}
