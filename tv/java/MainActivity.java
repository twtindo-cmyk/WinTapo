package io.wintapo.tv;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.ContentValues;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Environment;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.Looper;
import android.os.SystemClock;
import android.provider.MediaStore;
import android.text.InputType;
import android.text.TextUtils;
import android.view.*;
import android.widget.*;
import java.io.*;
import java.text.SimpleDateFormat;
import java.util.Date;
import java.util.Locale;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import org.json.JSONArray;
import org.json.JSONObject;
import static io.wintapo.tv.Screen.*;

// PhoneActivity shares login, camera selection, playback and capture with the TV.
public class MainActivity extends Activity {
    static { System.loadLibrary("wintapo_tv"); }
    private static native String request(int op,String arg,String secret);
    private static native long selectStream(int active);
    private static native int watch(long stream,String id,String model,VideoSink sink,boolean hd);
    private static native void listen(long stream);
    private static final ExecutorService worker=Executors.newSingleThreadExecutor();
    private static final ExecutorService ioWorker=Executors.newSingleThreadExecutor();
    // Dark Material 3 Expressive 10-foot palette.
    protected static final int BG=0xff0e1413,SURF_LOW=0xff141c1a,SURF_MED=0xff1b2322,SURF_HIGH=0xff26312f;
    protected static final int OUTLINE=0xff3d4a47,FG=0xffe6efec,MUTED=0xff9fb2ac;
    protected static final int MINT=0xff63dfb7,MINT_CONT=0xff06523f,ON_MINT_CONT=0xff96f7d2;
    private static final int ERR_CONT=0xff8c1d18,ON_ERR_CONT=0xffffdad6,WARN=0xffffc57b;
    private Screen screen=WAIT;
    private int channel;
    private boolean id,remember,emailMode=true,foreground;
    protected boolean offlineDemo,paused,osdVisible,playingReady,hd;
    private long ticket;
    private int frameHeight;
    private final Runnable hideOsd=this::dismissOsd;
    private final Runnable recTick=this::updateStatusBadge;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private HandlerThread copyThread;
    private Handler copyHandler;
    private SharedPreferences prefs;
    private Vault vault;
    private JSONArray cameras=new JSONArray();
    private VideoSink sink;
    protected SurfaceView video;
    protected LinearLayout badgeStack,osdBar;
    protected TextView statusBadge,titleBadge,stateCard,pauseBtn,recordBtn,prevBtn,nextBtn;
    private String lastEmail="",currentTitle="";
    protected String t(String en,String ind) { return id?ind:en; }
    protected int dp(int v) { return Math.round(getResources().getDisplayMetrics().density*v); }
    protected boolean phone() { return false; }
    protected void display(View root,boolean detail) { setContentView(root); }
    protected void onPicture(int width,int height) {}
    protected void onSound(byte[] data,boolean mulaw) {}
    protected void stopSound() {}
    protected void listenToCamera(boolean on) { listen(on && playingReady?ticket:0); }

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().setStatusBarColor(BG);
        getWindow().setNavigationBarColor(BG);
        prefs=getSharedPreferences("options",MODE_PRIVATE);
        id=prefs.getBoolean("id",false);
        vault=new Vault(this);
        ioWorker.execute(this::cleanupTempRecords);
        operation(4,"","");
    }

    private void cleanupTempRecords() {
        File[] stale=getCacheDir().listFiles((d,n)->n.startsWith("rec_") && n.endsWith(".mp4"));
        if(stale!=null) for(File f:stale) f.delete();
    }

    private Handler ensureCopyHandler() {
        if(copyThread==null) {
            copyThread=new HandlerThread("wt-copy");
            copyThread.start();
            copyHandler=new Handler(copyThread.getLooper());
        }
        return copyHandler;
    }

    protected LinearLayout box(boolean row) {
        LinearLayout l=new LinearLayout(this);
        l.setOrientation(row?LinearLayout.HORIZONTAL:LinearLayout.VERTICAL);
        l.setGravity(row?Gravity.CENTER_VERTICAL:Gravity.CENTER_HORIZONTAL);
        return l;
    }
    private LinearLayout page(Screen mode) {
        screen=mode;
        LinearLayout l=box(false);
        l.setBackgroundColor(BG);
        int side=dp(phone()?12:44),vert=dp(phone()?10:24);
        l.setPadding(side,vert,side,vert);
        display(l,screen.parent(offlineDemo)!=null);
        return l;
    }
    protected TextView text(String label,int size,int colour) {
        TextView v=new TextView(this);
        v.setText(label);
        v.setTextSize(size);
        v.setTextColor(colour);
        v.setGravity(Gravity.CENTER_VERTICAL);
        v.setPadding(dp(10),dp(4),dp(10),dp(4));
        return v;
    }
    protected GradientDrawable pillBg(int colour,int radiusDp,int strokeColour,int strokeDp) {
        GradientDrawable d=new GradientDrawable();
        d.setColor(colour);
        d.setCornerRadius(dp(radiusDp));
        if(strokeDp>0) d.setStroke(dp(strokeDp),strokeColour);
        return d;
    }
    protected TextView pillButton(String label,boolean accent,View.OnClickListener handler) {
        TextView b=text(label,15,accent?ON_MINT_CONT:FG);
        b.setMinHeight(dp(phone()?48:44));
        b.setMinWidth(dp(86));
        b.setPadding(dp(18),dp(8),dp(18),dp(8));
        b.setGravity(Gravity.CENTER);
        b.setFocusable(true);
        b.setClickable(true);
        b.setTypeface(Typeface.DEFAULT_BOLD);
        int baseBg=accent?MINT_CONT:SURF_MED;
        int baseFg=accent?ON_MINT_CONT:FG;
        b.setBackground(pillBg(baseBg,22,accent?MINT_CONT:OUTLINE,1));
        b.setOnClickListener(handler);
        if(phone()) {
            b.setForeground(new android.graphics.drawable.RippleDrawable(
                android.content.res.ColorStateList.valueOf(0x40ffffff),null,pillBg(Color.WHITE,24,0,0)));
            return b;
        }
        b.setOnFocusChangeListener((v,f)->{
            boolean activeRec=Boolean.TRUE.equals(v.getTag());
            int bg=activeRec?(f?0xffb3261e:ERR_CONT):(f?MINT_CONT:baseBg);
            int fg=activeRec?ON_ERR_CONT:(f?ON_MINT_CONT:baseFg);
            int ring=activeRec?ON_ERR_CONT:MINT;
            b.setBackground(pillBg(bg,22,f?ring:(activeRec?ERR_CONT:OUTLINE),f?3:1));
            b.setTextColor(fg);
            v.animate().scaleX(f?1.04f:1f).scaleY(f?1.04f:1f).setDuration(110).start();
        });
        return b;
    }
    private void applyRecButtonStyle(TextView b,boolean recording) {
        b.setTag(recording);
        boolean focused=b.hasFocus();
        int bg=recording?(focused?0xffb3261e:ERR_CONT):(focused?MINT_CONT:SURF_MED);
        int fg=recording?ON_ERR_CONT:(focused?ON_MINT_CONT:FG);
        int ring=recording?ON_ERR_CONT:MINT;
        b.setBackground(pillBg(bg,22,focused?ring:(recording?ERR_CONT:OUTLINE),focused?3:1));
        b.setTextColor(fg);
    }
    private void add(LinearLayout l,View v,int w,int h,float weight) {
        LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(w,h,weight);
        p.setMargins(dp(5),dp(4),dp(5),dp(4));
        l.addView(v,p);
    }
    private TextView logo() {
        TextView v=text(phone()?"WinTapo":"WinTapo TV",25,MINT);
        v.setTypeface(Typeface.DEFAULT_BOLD);
        return v;
    }
    private void language() {
        id=!id;
        prefs.edit().putBoolean("id",id).apply();
        if(screen==LIST) catalogue("");
        else form(screen==CODE,"");
    }
    private void updateCameras(JSONArray rows) {
        JSONObject old=cameras.optJSONObject(channel);
        if(old!=null) {
            for(int i=0;i<rows.length();i++) {
                if(old.optString("id").equals(rows.optJSONObject(i).optString("id"))) {
                    channel=i;
                    break;
                }
            }
        }
        cameras=rows;
    }
    private EditText field(String hint,int type) {
        EditText e=new EditText(this);
        e.setSingleLine(true);
        e.setInputType(type);
        e.setHint(hint);
        e.setTextSize(17);
        e.setHintTextColor(MUTED);
        e.setTextColor(FG);
        e.setPadding(dp(16),dp(10),dp(16),dp(10));
        e.setBackground(pillBg(SURF_MED,24,OUTLINE,1));
        e.setSaveEnabled(false);
        e.setImeOptions(android.view.inputmethod.EditorInfo.IME_FLAG_NO_EXTRACT_UI);
        e.setOnFocusChangeListener((v,f)->e.setBackground(pillBg(SURF_MED,24,f?MINT:OUTLINE,f?2:1)));
        return e;
    }

    private void form(boolean code,String message) {
        LinearLayout p=page(code?CODE:FORM);
        LinearLayout head=box(true);
        add(head,logo(),0,-2,1);
        add(head,pillButton(t(phone()?"Indonesia":"Bahasa Indonesia","English"),false,v->language()),-2,-2,0);
        add(p,head,-1,-2,0);
        ScrollView scroll=new ScrollView(this);
        add(p,scroll,phone()?-1:dp(500),0,1);
        LinearLayout form=box(false);
        int pad=dp(phone()?12:24);
        form.setPadding(pad,dp(20),pad,dp(20));
        form.setBackground(pillBg(SURF_LOW,24,OUTLINE,1));
        scroll.addView(form);
        String title=code?(emailMode?t("Check your email","Periksa email"):t("Check the Tapo app","Periksa aplikasi Tapo")):t("Sign in with TP-Link ID","Masuk dengan TP-Link ID");
        TextView heading=text(title,22,FG);
        heading.setTypeface(Typeface.DEFAULT_BOLD);
        add(form,heading,-1,-2,0);
        if(!message.isEmpty()) add(form,text(message,15,WARN),-1,-2,0);
        EditText email=field("TP-Link ID",InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS);
        email.setText(lastEmail);
        if(!code) add(form,email,-1,dp(50),0);
        EditText secret=field(code?t("Verification code","Kode verifikasi"):t("Password","Kata sandi"),
            code?InputType.TYPE_CLASS_NUMBER|InputType.TYPE_NUMBER_VARIATION_PASSWORD:
                InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_PASSWORD);
        add(form,secret,-1,dp(50),0);
        if(!code) {
            LinearLayout choice=box(!phone());
            TextView mode=pillButton("",false,null);
            Runnable label=()->mode.setText(emailMode?"2FA  ·  Email":t("2FA  ·  Tapo app","2FA  ·  Aplikasi Tapo"));
            label.run();
            mode.setOnClickListener(v->{ emailMode=!emailMode; label.run(); });
            add(choice,mode,phone()?-1:0,-2,phone()?0:1);
            CheckBox save=new CheckBox(this);
            save.setText(t("Stay signed in","Ingat sesi"));
            save.setTextColor(FG);
            save.setChecked(remember);
            save.setOnCheckedChangeListener((v,on)->remember=on);
            if(phone()) save.setMinHeight(dp(48));
            add(choice,save,phone()?-1:0,-2,phone()?0:1);
            add(form,choice,-1,-2,0);
        }
        TextView submit=pillButton(code?t("Verify","Verifikasi"):t("Sign in","Masuk"),true,v->{
            lastEmail=email.getText().toString().trim();
            if((!code && lastEmail.isEmpty())||secret.length()==0) {
                Toast.makeText(this,t("Complete the fields","Lengkapi kolom"),Toast.LENGTH_SHORT).show();
                return;
            }
            String s=secret.getText().toString();
            secret.getText().clear();
            operation(code?3:(emailMode?1:2),lastEmail,s);
        });
        add(form,submit,-1,-2,0);
        if(phone()) {
            secret.setImeOptions(android.view.inputmethod.EditorInfo.IME_ACTION_DONE);
            secret.setOnEditorActionListener((v,action,event)->{
                if(action!=android.view.inputmethod.EditorInfo.IME_ACTION_DONE) return false;
                submit.performClick();
                return true;
            });
        }
        add(form,pillButton(code?t("Back","Kembali"):t("Try offline demo","Coba demo offline"),false,v->{
            if(code) form(false,""); else showVideo(true);
        }),-1,-2,0);
        if(!phone()) { if(code) secret.requestFocus(); else email.requestFocus(); }
    }

    private void operation(int op,String arg,String secret) {
        LinearLayout p=page(WAIT);
        p.setGravity(Gravity.CENTER);
        p.addView(logo());
        p.addView(text(t("Please wait…","Mohon tunggu…"),17,MUTED));
        final boolean persist=remember;
        worker.execute(()->{
            try {
                String s=op==4?vault.load():secret;
                if(op==4 && s.isEmpty()) { post(()->form(false,"")); return; }
                JSONObject o=new JSONObject(request(op,arg,s));
                String status=o.optString("status");
                if(op==0) { vault.delete(); post(()->form(false,"")); return; }
                if("code".equals(status)) { post(()->form(true,"")); return; }
                if("badcode".equals(status)) { post(()->form(true,t("Check the latest code","Periksa kode terbaru"))); return; }
                if(!"ok".equals(status)) {
                    String error="network".equals(status)?t("Could not reach Tapo. Retry when online.","Tapo tidak terjangkau. Coba lagi saat online."):
                        t("Check your credentials or sign in again.","Periksa akun atau masuk lagi.");
                    post(()->{if(op==5) catalogue(error); else form(false,error);});
                    return;
                }
                String warning="";
                if(op>=1 && op<=3) {
                    try {
                        vault.delete();
                        if(persist) vault.save(o.getString("session"));
                    } catch(Exception ex) { warning=t("Check storage. Session preference could not be saved.","Periksa penyimpanan. Pilihan sesi gagal disimpan."); }
                }
                final JSONArray rows=o.getJSONArray("cameras");
                final String note=warning;
                post(()->{ lastEmail=""; updateCameras(rows); catalogue(note); });
            } catch(Exception ex) {
                post(()->form(false,t("Session storage unavailable. Check device settings.","Sesi tidak tersedia. Periksa setelan perangkat.")));
            }
        });
    }
    private void post(Runnable r) {
        ui.post(()->{if(!isFinishing()&&!isDestroyed()) r.run();});
    }

    private void settings() {
        String[] options={t("Refresh camera list","Segarkan daftar kamera"),t("Bahasa Indonesia","English"),t("Sign out","Keluar")};
        new AlertDialog.Builder(this).setTitle(t("Settings","Setelan")+"  ·  ganTech")
            .setItems(options,(dialog,which)->{
                if(which==0) operation(5,"","");
                else if(which==1) language();
                else new AlertDialog.Builder(this)
                    .setMessage(t("Remove the saved session on this device?","Hapus sesi tersimpan di perangkat ini?"))
                    .setNegativeButton(t("Cancel","Batal"),null)
                    .setPositiveButton(t("Sign out","Keluar"),(d,x)->{cameras=new JSONArray();remember=false;channel=0;operation(0,"","");}).show();
            }).setNegativeButton(t("Done","Selesai"),null).show();
    }

    private void catalogue(String note) {
        stopVideo();
        LinearLayout p=page(LIST);
        LinearLayout top=box(true);
        add(top,logo(),0,-2,1);
        TextView options=pillButton(t("Settings","Setelan"),false,v->settings());
        add(top,options,-2,-2,0);
        add(p,top,-1,-2,0);
        String hint=note.isEmpty()?(phone()?t("Cameras","Kamera")+"  ·  "+cameras.length():
            t("Select a camera with OK  ·  One SD feed at a time (1 GB RAM mode)","Pilih kamera dengan OK  ·  Satu video SD aktif (mode RAM 1 GB)")):note;
        TextView sub=text(hint,14,note.isEmpty()?MUTED:WARN);
        add(p,sub,-1,-2,0);
        if(cameras.length()==0) {
            p.addView(text(t("Pair a camera in Tapo, then refresh the list in Settings.","Tambahkan kamera di Tapo, lalu segarkan daftar di Setelan."),18,FG));
            options.requestFocus();
            return;
        }
        channel=Math.min(channel,cameras.length()-1);
        GridView grid=new GridView(this);
        grid.setNumColumns(phone()?GridView.AUTO_FIT:3);
        if(phone()) grid.setColumnWidth(dp(250));
        grid.setHorizontalSpacing(dp(14));
        grid.setVerticalSpacing(dp(14));
        grid.setPadding(dp(4),dp(12),dp(4),dp(12));
        grid.setClipToPadding(false);
        grid.setStretchMode(GridView.STRETCH_COLUMN_WIDTH);
        grid.setSelector(new android.graphics.drawable.ColorDrawable(Color.TRANSPARENT));
        grid.setAdapter(new BaseAdapter() {
            public int getCount(){return cameras.length();}
            public Object getItem(int i){return cameras.optJSONObject(i);}
            public long getItemId(int i){return i;}
            public View getView(int i,View recycled,ViewGroup parent) {
                LinearLayout card;
                if(recycled instanceof LinearLayout) {
                    card=(LinearLayout)recycled;
                } else {
                    card=box(false);
                    card.setGravity(Gravity.START|Gravity.CENTER_VERTICAL);
                    card.setPadding(dp(18),dp(16),dp(18),dp(16));
                    card.setMinimumHeight(dp(116));
                    TextView name=text("",18,FG);
                    name.setTypeface(Typeface.DEFAULT_BOLD);
                    name.setLines(phone()?1:2);
                    name.setEllipsize(TextUtils.TruncateAt.END);
                    name.setPadding(0,0,0,dp(4));
                    TextView meta=text("",13,MUTED);
                    meta.setSingleLine(true);
                    meta.setEllipsize(TextUtils.TruncateAt.END);
                    meta.setPadding(0,0,0,0);
                    TextView stateLine=text("",12,MINT);
                    stateLine.setPadding(0,dp(8),0,0);
                    card.addView(name);
                    card.addView(meta);
                    card.addView(stateLine);
                }
                JSONObject c=cameras.optJSONObject(i);
                TextView name=(TextView)card.getChildAt(0);
                TextView meta=(TextView)card.getChildAt(1);
                TextView stateLine=(TextView)card.getChildAt(2);
                name.setText(c.optString("name"));
                meta.setText(c.optString("model")+(c.optBoolean("shared")?t("  ·  Shared","  ·  Dibagikan"):""));
                boolean online=!c.isNull("online") && c.optBoolean("online");
                boolean offline=!c.isNull("online") && !c.optBoolean("online");
                stateLine.setText(online?t("●  Ready","●  Siap"):offline?t("○  Offline","○  Offline"):t("●  Camera ","●  Kamera ")+(i+1));
                stateLine.setTextColor(online?MINT:MUTED);
                styleCard(card,i==channel && grid.hasFocus());
                return card;
            }
        });
        grid.setOnItemClickListener((v,row,i,k)->{channel=i;showVideo(false);});
        grid.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener(){
            public void onNothingSelected(AdapterView<?> a){}
            public void onItemSelected(AdapterView<?> a,View v,int i,long k){
                channel=i;
                for(int n=0;n<grid.getChildCount();n++) {
                    View child=grid.getChildAt(n);
                    int pos=grid.getFirstVisiblePosition()+n;
                    styleCard(child,pos==i && grid.hasFocus());
                }
            }
        });
        grid.setOnFocusChangeListener((v,f)->{
            for(int n=0;n<grid.getChildCount();n++) {
                View child=grid.getChildAt(n);
                int pos=grid.getFirstVisiblePosition()+n;
                styleCard(child,f && pos==channel);
            }
        });
        add(p,grid,-1,0,1);
        int selected=channel;
        if(!phone()) grid.requestFocus();
        grid.setSelection(selected);
    }

    private void styleCard(View card,boolean focused) {
        card.setBackground(pillBg(focused?MINT_CONT:SURF_MED,18,focused?MINT:OUTLINE,focused?3:1));
        if(phone()) {
            card.setForeground(new android.graphics.drawable.RippleDrawable(
                android.content.res.ColorStateList.valueOf(0x4063dfb7),null,pillBg(Color.WHITE,18,0,0)));
            return;
        }
        if(card instanceof LinearLayout) {
            LinearLayout l=(LinearLayout)card;
            if(l.getChildCount()>=2) {
                ((TextView)l.getChildAt(0)).setTextColor(focused?ON_MINT_CONT:FG);
                ((TextView)l.getChildAt(1)).setTextColor(focused?0xffcbf7e6:MUTED);
            }
        }
        card.animate().scaleX(focused?1.03f:1f).scaleY(focused?1.03f:1f).setDuration(110).start();
    }

    private void showVideo(boolean demo) {
        offlineDemo=demo;
        hd=false;
        paused=false;
        playingReady=false;
        osdVisible=false;
        screen=VIDEO;
        FrameLayout frame=new FrameLayout(this);
        frame.setBackgroundColor(Color.BLACK);
        video=new SurfaceView(this);
        frame.addView(video,new FrameLayout.LayoutParams(-1,-1,Gravity.CENTER));

        // Top-right stacked pills keep the camera's top-left date/time OSD unobstructed.
        badgeStack=box(false);
        badgeStack.setGravity(Gravity.END);
        statusBadge=text("",13,FG);
        statusBadge.setTypeface(Typeface.DEFAULT_BOLD);
        statusBadge.setPadding(dp(12),dp(5),dp(12),dp(5));
        titleBadge=text("",12,FG);
        titleBadge.setSingleLine(true);
        titleBadge.setEllipsize(TextUtils.TruncateAt.END);
        titleBadge.setMaxWidth(dp(phone()?210:360));
        titleBadge.setPadding(dp(11),dp(4),dp(11),dp(4));
        titleBadge.setBackground(pillBg(0xb80e1413,12,0x33ffffff,1));
        badgeStack.addView(statusBadge);
        LinearLayout.LayoutParams tp=new LinearLayout.LayoutParams(-2,-2);
        tp.topMargin=dp(5);
        badgeStack.addView(titleBadge,tp);
        FrameLayout.LayoutParams bp=new FrameLayout.LayoutParams(-2,-2,Gravity.TOP|Gravity.END);
        bp.setMargins(0,dp(phone()?10:18),dp(phone()?12:22),0);
        frame.addView(badgeStack,bp);

        // Fullscreen state scrim for connecting / paused / interrupted.
        stateCard=text("",18,FG);
        stateCard.setGravity(Gravity.CENTER);
        stateCard.setBackgroundColor(0xe60e1413);
        frame.addView(stateCard,new FrameLayout.LayoutParams(-1,-1));

        // The transport actions are shared, the layout follows the input device.
        osdBar=box(true);
        osdBar.setPadding(dp(12),dp(10),dp(12),dp(10));
        osdBar.setBackground(pillBg(0xe6141c1a,28,OUTLINE,1));
        prevBtn=pillButton(t("◀ Prev","◀ Sblm"),false,v->stepCamera(-1));
        pauseBtn=pillButton(t("Pause","Jeda"),false,v->togglePause());
        TextView shotBtn=pillButton(t("Screenshot","Tangkapan"),false,v->takeScreenshot());
        recordBtn=pillButton(t("● Record","● Rekam"),false,v->toggleRecord());
        nextBtn=pillButton(t("Next ▶","Lanjut ▶"),false,v->stepCamera(1));
        TextView backBtn=pillButton(t("Back","Kembali"),false,v->backToParent());
        addControls(frame,shotBtn,backBtn);
        boolean multi=!offlineDemo && cameras.length()>1;
        prevBtn.setVisibility(multi?View.VISIBLE:View.GONE);
        nextBtn.setVisibility(multi?View.VISIBLE:View.GONE);
        osdBar.setVisibility(View.GONE);
        video.getHolder().addCallback(new SurfaceHolder.Callback(){
            public void surfaceCreated(SurfaceHolder h){if(video!=null && video.getHolder()==h && !paused) startVideo();}
            public void surfaceChanged(SurfaceHolder h,int f,int w,int height){}
            public void surfaceDestroyed(SurfaceHolder h){if(video!=null && video.getHolder()==h) { finalizeRecording(); cancel(); }}
        });
        display(frame,screen.parent(offlineDemo)!=null);
    }

    protected void addControls(FrameLayout frame,TextView shotBtn,TextView backBtn) {
        for(TextView btn:new TextView[]{prevBtn,pauseBtn,shotBtn,recordBtn,nextBtn,backBtn}) {
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-2,-2);
            lp.setMargins(dp(4),0,dp(4),0);
            osdBar.addView(btn,lp);
        }
        FrameLayout.LayoutParams op=new FrameLayout.LayoutParams(-2,-2,Gravity.BOTTOM|Gravity.CENTER_HORIZONTAL);
        op.bottomMargin=dp(24);
        frame.addView(osdBar,op);
    }

    protected void tapVideo() {
        if(screen!=VIDEO) return;
        if(paused) togglePause();
        else if(sink==null) startVideo();
        else if(osdVisible) dismissOsd();
        else showOsd(false,true);
    }

    protected void changeQuality() {
        if(screen!=VIDEO || offlineDemo) return;
        hd=!hd;
        if(!paused) startVideo();
    }

    private void stepCamera(int step) {
        if(offlineDemo || cameras.length()<=1) return;
        finalizeRecording();
        paused=false;
        channel=(channel+step+cameras.length())%cameras.length();
        startVideo();
    }

    protected void showOsd(boolean focusPause,boolean autoHide) {
        if(osdBar==null) return;
        ui.removeCallbacks(hideOsd);
        osdVisible=true;
        osdBar.setVisibility(View.VISIBLE);
        pauseBtn.setText(paused?t("Resume","Lanjut"):t("Pause","Jeda"));
        if(focusPause) pauseBtn.requestFocus();
        if(autoHide && !paused) ui.postDelayed(hideOsd,5200);
    }

    private void dismissOsd() {
        if(osdBar==null || paused || sink==null) return;
        ui.removeCallbacks(hideOsd);
        osdVisible=false;
        osdBar.setVisibility(View.GONE);
    }

    private void togglePause() {
        if(screen!=VIDEO) return;
        if(!paused) {
            finalizeRecording();
            paused=true;
            playingReady=false;
            cancel();
            stateCard.setVisibility(View.VISIBLE);
            stateCard.setText(currentTitle+t("\nStream paused  ·  Press Resume to reconnect","\nVideo dijeda  ·  Tekan Lanjut untuk menyambung"));
            updateStatusBadge();
            showOsd(true,false);
        } else {
            paused=false;
            startVideo();
        }
    }

    private void updateStatusBadge() {
        if(statusBadge==null) return;
        ui.removeCallbacks(recTick);
        boolean rec=sink!=null && sink.isRecording();
        if(rec) {
            long secs=sink.recordingElapsedMs()/1000;
            String dur=String.format(Locale.US,"%02d:%02d",secs/60,secs%60);
            statusBadge.setText("● REC  "+dur);
            statusBadge.setTextColor(ON_ERR_CONT);
            statusBadge.setBackground(pillBg(ERR_CONT,12,ERR_CONT,0));
            ui.postDelayed(recTick,500);
        } else if(paused) {
            statusBadge.setText(t("PAUSED","DIJEDA"));
            statusBadge.setTextColor(WARN);
            statusBadge.setBackground(pillBg(0xc02c2414,12,WARN,1));
        } else if(offlineDemo) {
            statusBadge.setText("● DEMO");
            statusBadge.setTextColor(ON_MINT_CONT);
            statusBadge.setBackground(pillBg(0xc006523f,12,0x5563dfb7,1));
        } else {
            String quality=hd?"HD":"SD";
            if(phone() && frameHeight>0) quality+="  ·  "+frameHeight+"p";
            statusBadge.setText("● LIVE  ·  "+quality);
            statusBadge.setTextColor(MINT);
            statusBadge.setBackground(pillBg(0xc00e1413,12,0x5563dfb7,1));
        }
        if(recordBtn!=null) {
            recordBtn.setText(rec?t("■ Stop","■ Stop"):t("● Record","● Rekam"));
            applyRecButtonStyle(recordBtn,rec);
        }
        if(titleBadge!=null) titleBadge.setText(currentTitle);
    }

    private String safeName(String raw) {
        String s=raw.replaceAll("[^A-Za-z0-9_-]+","_").replaceAll("^_+|_+$","");
        if(s.isEmpty()) s="camera";
        return s.length()>32?s.substring(0,32):s;
    }

    private String timestamp() {
        return new SimpleDateFormat("yyyyMMdd_HHmmss",Locale.US).format(new Date());
    }

    private void saveToDownloads(String fileName,String mime,File srcFile,byte[] bytes) {
        ioWorker.execute(()->{
            String msg=null;
            boolean ok=false;
            try {
                if(Build.VERSION.SDK_INT>=29) {
                    ContentValues cv=new ContentValues();
                    cv.put(MediaStore.Downloads.DISPLAY_NAME,fileName);
                    cv.put(MediaStore.Downloads.MIME_TYPE,mime);
                    cv.put(MediaStore.Downloads.RELATIVE_PATH,Environment.DIRECTORY_DOWNLOADS+"/WinTapo");
                    cv.put(MediaStore.Downloads.IS_PENDING,1);
                    Uri uri=getContentResolver().insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI,cv);
                    if(uri==null) throw new IOException("MediaStore insert failed");
                    try(OutputStream out=getContentResolver().openOutputStream(uri)) {
                        if(out==null) throw new IOException("Output stream unavailable");
                        if(bytes!=null) out.write(bytes);
                        else copyFile(srcFile,out);
                    }
                    cv.clear();
                    cv.put(MediaStore.Downloads.IS_PENDING,0);
                    getContentResolver().update(uri,cv,null,null);
                    msg=t("Saved to Download/WinTapo/","Tersimpan di Download/WinTapo/")+fileName;
                    ok=true;
                } else {
                    File dir=new File(getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS),"WinTapo");
                    if(!dir.exists() && !dir.mkdirs()) throw new IOException("Folder unavailable");
                    File outFile=new File(dir,fileName);
                    try(FileOutputStream out=new FileOutputStream(outFile)) {
                        if(bytes!=null) out.write(bytes);
                        else copyFile(srcFile,out);
                    }
                    msg=t("Saved: ","Tersimpan: ")+outFile.getName();
                    ok=true;
                }
            } catch(Exception ex) {
                msg=t("Could not save capture.","Gagal menyimpan hasil tangkapan.");
            } finally {
                if(srcFile!=null) srcFile.delete();
            }
            final String textMsg=msg;
            final boolean saved=ok;
            post(()->Toast.makeText(this,textMsg,saved?Toast.LENGTH_SHORT:Toast.LENGTH_LONG).show());
        });
    }

    private static void copyFile(File src,OutputStream out) throws IOException {
        byte[] buf=new byte[16384];
        try(InputStream in=new FileInputStream(src)) {
            int n;
            while((n=in.read(buf))>0) out.write(buf,0,n);
        }
    }

    private void takeScreenshot() {
        if(video==null || paused || !playingReady || sink==null) {
            Toast.makeText(this,t("Wait for live video first.","Tunggu video tampil dulu."),Toast.LENGTH_SHORT).show();
            return;
        }
        if(Build.VERSION.SDK_INT<26) {
            Toast.makeText(this,t("Screenshot needs Android 8+.","Tangkapan butuh Android 8+."),Toast.LENGTH_SHORT).show();
            return;
        }
        int vw=video.getWidth(),vh=video.getHeight();
        if(vw<16 || vh<16) return;
        float scale=vw>1280?(1280f/vw):1f;
        int bw=Math.max(16,Math.round(vw*scale)),bh=Math.max(16,Math.round(vh*scale));
        final Bitmap bmp=Bitmap.createBitmap(bw,bh,Bitmap.Config.ARGB_8888);
        final String fileName="WinTapo_"+safeName(currentTitle)+"_"+timestamp()+".png";
        PixelCopy.request(video,bmp,result->{
            if(result!=PixelCopy.SUCCESS) {
                bmp.recycle();
                post(()->Toast.makeText(this,t("Screenshot failed.","Tangkapan layar gagal."),Toast.LENGTH_SHORT).show());
                return;
            }
            ioWorker.execute(()->{
                byte[] png=null;
                try(ByteArrayOutputStream bos=new ByteArrayOutputStream()) {
                    if(bmp.compress(Bitmap.CompressFormat.PNG,100,bos)) png=bos.toByteArray();
                } catch(IOException ignored) {
                } finally {
                    bmp.recycle();
                }
                if(png!=null) saveToDownloads(fileName,"image/png",null,png);
                else post(()->Toast.makeText(this,t("Screenshot encode failed.","Gagal mengolah gambar."),Toast.LENGTH_SHORT).show());
            });
        },ensureCopyHandler());
        showOsd(false,true);
    }

    private void toggleRecord() {
        if(sink==null || paused || !playingReady) {
            Toast.makeText(this,t("Wait for live video first.","Tunggu video tampil dulu."),Toast.LENGTH_SHORT).show();
            return;
        }
        if(sink.isRecording()) {
            finalizeRecording();
            showOsd(false,true);
        } else {
            File tmp=new File(getCacheDir(),"rec_"+System.currentTimeMillis()+".mp4");
            if(sink.startRecording(tmp)) {
                updateStatusBadge();
                Toast.makeText(this,t("Recording started…","Perekaman dimulai…"),Toast.LENGTH_SHORT).show();
                showOsd(false,true);
            } else {
                Toast.makeText(this,t("Could not start recording.","Gagal memulai rekaman."),Toast.LENGTH_SHORT).show();
            }
        }
    }

    private void finalizeRecording() {
        ui.removeCallbacks(recTick);
        if(sink==null || !sink.isRecording()) return;
        File saved=sink.stopRecording();
        updateStatusBadge();
        if(saved!=null) {
            String fileName="WinTapo_"+safeName(currentTitle)+"_"+timestamp()+".mp4";
            saveToDownloads(fileName,"video/mp4",saved,null);
        }
    }

    private void cancel() {
        ui.removeCallbacks(recTick);
        ui.removeCallbacks(hideOsd);
        playingReady=false;
        ticket=selectStream(0);
        stopSound();
        if(sink!=null) { sink.stopped=true; sink=null; }
        getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
    }
    private void stopVideo() {
        if(video==null) return;
        finalizeRecording();
        cancel();
        video=null;
        osdBar=badgeStack=null;
        statusBadge=titleBadge=stateCard=pauseBtn=recordBtn=prevBtn=nextBtn=null;
    }
    private void startVideo() {
        if(!screen.mayPlay(foreground,paused,video!=null && video.getHolder().getSurface().isValid())) return;
        finalizeRecording();
        cancel();
        playingReady=false;
        final boolean demo=offlineDemo;
        final boolean requestHd=hd;
        frameHeight=0;
        final JSONObject camera=demo?null:cameras.optJSONObject(channel);
        currentTitle=demo?t("Offline demo","Demo offline"):camera.optString("name");
        long current=selectStream(1);
        ticket=current;
        stateCard.setVisibility(View.VISIBLE);
        if(phone()) badgeStack.setVisibility(View.GONE);
        stateCard.setText(currentTitle+t("   ·   Connecting…","   ·   Menghubungkan…"));
        boolean multi=!demo && cameras.length()>1;
        prevBtn.setVisibility(multi?View.VISIBLE:View.GONE);
        nextBtn.setVisibility(multi?View.VISIBLE:View.GONE);
        updateStatusBadge();
        if(phone()) showOsd(false,false);
        VideoSink target=new VideoSink(video.getHolder().getSurface(),(width,height)->post(()->{
            if(current!=ticket)return;
            playingReady=true;
            frameHeight=height;
            onPicture(width,height);
            getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            stateCard.setVisibility(View.GONE);
            badgeStack.setVisibility(View.VISIBLE);
            updateStatusBadge();
            showOsd(false,true);
        }),this::onSound);
        sink=target;
        worker.execute(()->{
            if(target.stopped)return;
            try(VideoSink resource=target) {
                int error=demo?demo(resource):watch(current,camera.optString("id"),camera.optString("model"),resource,requestHd);
                if(error==0) return;
                // Finalise before close() can discard an in-progress recording.
                File rec=resource.stopRecording();
                if(rec!=null) saveToDownloads("WinTapo_"+safeName(camera==null?"Demo":camera.optString("name"))+"_"+timestamp()+".mp4","video/mp4",rec,null);
                post(()->{
                    if(current!=ticket)return;
                    cancel();
                    stateCard.setVisibility(View.VISIBLE);
                    stateCard.setText((error==2?t("Unsupported video","Video tidak didukung"):t("Stream interrupted","Video terputus"))+
                        (phone()?t("\nTap video to retry","\nKetuk video untuk mencoba lagi"):
                            t("\nOK to retry  ·  Back to list","\nOK untuk coba lagi  ·  Kembali ke daftar")));
                    if(phone()) {
                        badgeStack.setVisibility(View.GONE);
                        updateStatusBadge();
                        showOsd(false,false);
                    } else {
                        osdVisible=false;
                        osdBar.setVisibility(View.GONE);
                    }
                });
            }
        });
    }
    private int demo(VideoSink target) {
        try {
            while(!target.stopped) {
                try(DataInputStream in=new DataInputStream(new BufferedInputStream(getAssets().open("sd.h264pack")))) {
                    for(int i=0;i<180&&!target.stopped;i++) {
                        int n=Integer.reverseBytes(in.readInt());
                        if(n<1||n>1048576)return 2;
                        byte[] data=new byte[n];
                        in.readFully(data);
                        if(!target.onFrame(data,-1))return 2;
                        SystemClock.sleep(66);
                    }
                }
            }
        } catch(IOException ignored) {return 2;}
        return 0;
    }
    @Override public boolean onKeyDown(int k,KeyEvent e) {
        if(screen==VIDEO) {
            if(k==KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE && e.getRepeatCount()==0) {
                togglePause();
                return true;
            }
            if(sink==null && !paused) {
                if((k==KeyEvent.KEYCODE_DPAD_CENTER||k==KeyEvent.KEYCODE_ENTER) && e.getRepeatCount()==0) {
                    startVideo();
                    return true;
                }
            } else if(osdVisible) {
                ui.removeCallbacks(hideOsd);
                if(!paused) ui.postDelayed(hideOsd,5200);
                return super.onKeyDown(k,e);
            } else if(e.getRepeatCount()==0) {
                if(k==KeyEvent.KEYCODE_DPAD_CENTER||k==KeyEvent.KEYCODE_ENTER||k==KeyEvent.KEYCODE_DPAD_UP||k==KeyEvent.KEYCODE_DPAD_DOWN) {
                    showOsd(true,true);
                    return true;
                }
                if(!offlineDemo && (k==KeyEvent.KEYCODE_DPAD_LEFT||k==KeyEvent.KEYCODE_DPAD_RIGHT) && cameras.length()>1) {
                    stepCamera(k==KeyEvent.KEYCODE_DPAD_LEFT?-1:1);
                    return true;
                }
            }
        }
        return super.onKeyDown(k,e);
    }
    protected void backToParent() {
        Screen parent=screen.parent(offlineDemo);
        if(screen==VIDEO) stopVideo();
        if(parent==FORM) form(false,"");
        else if(parent==LIST) catalogue("");
    }

    @Override public void onBackPressed() {
        if(screen.parent(offlineDemo)!=null) backToParent();
        else super.onBackPressed();
    }
    @Override protected void onResume() {
        super.onResume();
        foreground=true;
        if(screen==VIDEO) startVideo();
    }
    @Override protected void onPause() {
        foreground=false;
        if(screen==VIDEO) { finalizeRecording(); cancel(); }
        super.onPause();
    }
    @Override protected void onDestroy() {
        stopVideo();
        ui.removeCallbacksAndMessages(null);
        if(copyThread!=null) { copyThread.quitSafely(); copyThread=null; copyHandler=null; }
        super.onDestroy();
    }
}
