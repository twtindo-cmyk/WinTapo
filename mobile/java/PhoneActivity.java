package com.gantech.wintapo.mobile;

import android.graphics.Insets;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.inputmethod.InputMethodManager;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;
import android.window.OnBackInvokedCallback;
import android.window.OnBackInvokedDispatcher;
import org.json.JSONObject;
import static com.gantech.wintapo.mobile.WallIcon.Shape.*;

// A touch-first launcher. Authentication, stream cancellation and capture use
// the same code as TV, with a separate app sandbox and a separate signing key.
public final class PhoneActivity extends CameraWall {
    private final CameraAudio audio=new CameraAudio();
    private final Handler ui=new Handler(Looper.getMainLooper());
    private TextView sound,quality,device,zoomReset;
    private int picWidth=16,picHeight=9;
    private FrameLayout viewport;
    private LinearLayout controls;
    private BackHandler back;
    private boolean listening;
    private final Runnable noAudio=()->{
        if(listening && !audio.hasSamples()) audioUnavailable();
    };

    @Override protected void display(View root,boolean detail) {
        Window window=getWindow();
        if(Build.VERSION.SDK_INT<35) {
            window.setStatusBarColor(BG);
            window.setNavigationBarColor(BG);
        }
        FrameLayout safe=new FrameLayout(this);
        safe.setBackgroundColor(BG);
        if(Build.VERSION.SDK_INT>=30) ModernWindow.edgeToEdge(window,safe);
        if(!(root instanceof FrameLayout)) {
            viewport=null;
            controls=null;
            sound=quality=device=zoomReset=null;
        }
        safe.addView(root,new FrameLayout.LayoutParams(-1,-1));
        setContentView(safe);
        safe.requestApplyInsets();
        if(Build.VERSION.SDK_INT>=30) ModernWindow.apply(window,light);
        else {
            // Android 9 and 10 already fit the content to system bars, cutouts
            // and the keyboard with adjustResize. Extra padding would count twice.
            View decor=window.getDecorView();
            int flags=View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR | View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
            int current=decor.getSystemUiVisibility();
            decor.setSystemUiVisibility(light?current|flags:current&~flags);
            InputMethodManager keyboard=getSystemService(InputMethodManager.class);
            if(keyboard!=null && decor.getWindowToken()!=null)
                keyboard.hideSoftInputFromWindow(decor.getWindowToken(),0);
        }
        // On Android 16 the legacy onBackPressed callback is no longer enough.
        if(Build.VERSION.SDK_INT>=33) {
            if(back==null) back=new BackHandler();
            back.setDetail(detail || editingOrder());
        }
    }
    @Override protected void orderModeChanged() {
        if(Build.VERSION.SDK_INT>=33 && back!=null) back.setDetail(offlineDemo || editingOrder());
    }

    // Keep framework types introduced in API 30 out of the legacy code path.
    private static final class ModernWindow {
        static void edgeToEdge(Window window,View safe) {
            window.setDecorFitsSystemWindows(false);
            safe.setOnApplyWindowInsetsListener((v,insets)->{
                Insets i=insets.getInsets(WindowInsets.Type.systemBars() |
                    WindowInsets.Type.displayCutout() | WindowInsets.Type.ime());
                v.setPadding(i.left,i.top,i.right,i.bottom);
                return insets;
            });
        }
        static void apply(Window window,boolean light) {
            WindowInsetsController bars=window.getInsetsController();
            if(bars==null) return;
            int lightBars=WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS |
                WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
            bars.setSystemBarsAppearance(light?lightBars:0,lightBars);
            bars.hide(WindowInsets.Type.ime());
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
            button.setPadding(dp(3),dp(5),dp(3),dp(5));
            button.setAutoSizeTextTypeUniformWithConfiguration(11,13,1,TypedValue.COMPLEX_UNIT_SP);
            button.setCompoundDrawablePadding(dp(2));
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,dp(56),1);
            lp.setMargins(dp(2),dp(3),dp(2),dp(3));
            row.addView(button,lp);
        }
        controls.addView(row,new LinearLayout.LayoutParams(-1,-2));
    }

    @Override protected FrameLayout playerFrame() {
        // Size the SurfaceView and controls before the first layout pass.
        // A layout listener can otherwise leave a portrait-sized video for
        // a frame (or until another invalidation) when rotating the phone.
        return new FrameLayout(this) {
            @Override protected void onMeasure(int widthSpec,int heightSpec) {
                if(this==viewport && video!=null && controls!=null)
                    fitVideo(MeasureSpec.getSize(widthSpec),MeasureSpec.getSize(heightSpec));
                super.onMeasure(widthSpec,heightSpec);
            }
        };
    }

    @Override protected void addControls(FrameLayout frame,TextView shot,TextView backBtn) {
        viewport=frame;
        picWidth=16;
        picHeight=9;
        frame.setOnClickListener(v->tapVideo());
        frame.setMotionEventSplittingEnabled(false);
        frame.setOnTouchListener(new ZoomTouch(frame,zoom,()->playingReady,this::applyZoom));
        frame.setContentDescription(t("Show or hide playback controls","Tampilkan atau sembunyikan kontrol"));
        zoomReset=pillButton("",true,v->{zoom.reset();applyZoom();});
        zoomReset.setVisibility(View.GONE);
        zoomReset.setMinWidth(dp(72));
        zoomReset.setPadding(dp(12),0,dp(12),0);
        zoomReset.setTextSize(13);
        LinearLayout.LayoutParams resetParams=new LinearLayout.LayoutParams(-2,dp(48));
        resetParams.topMargin=dp(5);
        badgeStack.addView(zoomReset,resetParams);
        osdBar.setOrientation(LinearLayout.VERTICAL);
        osdBar.setPadding(dp(6),dp(5),dp(6),dp(5));
        osdBar.setBackground(pillBg(0xf2141c1a,26,OUTLINE,1));
        device=text("",13,MUTED);
        device.setGravity(Gravity.CENTER);
        osdBar.addView(device,new LinearLayout.LayoutParams(-1,-2));
        controls=box(false);
        osdBar.addView(controls,new LinearLayout.LayoutParams(-1,-2));
        shot.setText(t("Photo","Foto"));
        shot.setContentDescription(t("Save screenshot","Simpan tangkapan layar"));
        prevBtn.setText(t("Prev","Sebelum"));
        nextBtn.setText(t("Next","Berikut"));
        prevBtn.setContentDescription(t("Previous camera","Kamera sebelumnya"));
        nextBtn.setContentDescription(t("Next camera","Kamera berikutnya"));
        prevBtn.setCompoundDrawablesRelative(null,icon(PREVIOUS,FG,20),null,null);
        nextBtn.setCompoundDrawablesRelative(null,icon(NEXT,FG,20),null,null);
        backBtn.setCompoundDrawablesRelative(null,icon(BACK,FG,20),null,null);
        shot.setCompoundDrawablesRelative(null,icon(PHOTO,FG,20),null,null);
        sound=pillButton("",false,v->toggleSound());
        sound.setVisibility(offlineDemo?View.GONE:View.VISIBLE);
        quality=pillButton("SD",false,v->{
            changeQuality();
            qualityLabel();
        });
        quality.setVisibility(offlineDemo?View.GONE:View.VISIBLE);
        qualityLabel();
        soundLabel();
        transportChanged(false);
        row(pauseBtn,sound,shot,recordBtn);
        row(prevBtn,quality,nextBtn,backBtn);
        FrameLayout.LayoutParams p=new FrameLayout.LayoutParams(-1,-2,Gravity.BOTTOM|Gravity.CENTER_HORIZONTAL);
        p.setMargins(dp(8),0,dp(8),dp(8));
        frame.addView(osdBar,p);
    }

    @Override protected void cameraChanged(JSONObject camera) {
        if(camera!=null && device!=null) device.setText(modelLabel(camera));
    }

    @Override protected void transportChanged(boolean recording) {
        pauseBtn.setBackground(pillBg(MINT_CONT,22,0,0));
        pauseBtn.setTextColor(ON_MINT_CONT);
        pauseBtn.setCompoundDrawablesRelative(null,icon(paused?PLAY:PAUSE,ON_MINT_CONT,20),null,null);
        recordBtn.setText(recording?t("Stop","Stop"):t("Record","Rekam"));
        recordBtn.setCompoundDrawablesRelative(null,icon(recording?STOP:RECORD,recording?ON_ERR_CONT:0xffffb4ab,20),null,null);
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
        if(viewport!=null) viewport.requestLayout();
    }

    @Override protected void applyZoom() {
        super.applyZoom();
        if(zoomReset==null) return;
        zoomReset.setVisibility(zoom.active()?View.VISIBLE:View.GONE);
        if(zoom.active()) {
            String scale=zoom.percent()+"%";
            zoomReset.setText(scale+"  ×");
            zoomReset.setContentDescription(scale+t(", reset zoom",", atur ulang zoom"));
        }
    }

    private void fitVideo(int w,int h) {
        if(w==0 || h==0) return;
        int[] size=PlaybackMath.fit(w,h,picWidth,picHeight);
        FrameLayout.LayoutParams p=(FrameLayout.LayoutParams)video.getLayoutParams();
        p.width=size[0];
        p.height=size[1];
        // Use a single row on wide screens to leave more of the picture visible.
        boolean wide=w>h && w>=dp(640) && getResources().getConfiguration().fontScale<=1.2f;
        int direction=wide?LinearLayout.HORIZONTAL:LinearLayout.VERTICAL;
        if(controls.getOrientation()!=direction) {
            controls.setOrientation(direction);
            for(int i=0;i<controls.getChildCount();i++)
                controls.getChildAt(i).setLayoutParams(new LinearLayout.LayoutParams(wide?0:-1,-2,wide?1:0));
        }
        FrameLayout.LayoutParams bar=(FrameLayout.LayoutParams)osdBar.getLayoutParams();
        int width=Math.min(dp(wide?760:520),w-dp(16));
        if(width>0) bar.width=width;
    }

    private void soundLabel() {
        if(sound==null) return;
        sound.setText(listening?t("Mute","Bisukan"):t("Listen","Dengar"));
        sound.setTextColor(listening?ON_MINT_CONT:FG);
        sound.setCompoundDrawablesRelative(null,icon(listening?MUTE:SOUND,listening?ON_MINT_CONT:FG,20),null,null);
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
