package io.wintapo.tv;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.text.InputType;
import android.view.*;
import android.widget.*;
import java.io.*;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import org.json.JSONArray;
import org.json.JSONObject;

public final class MainActivity extends Activity {
    static { System.loadLibrary("wintapo_tv"); }
    private static native String request(int op,String arg,String secret);
    private static native long selectStream(int active);
    private static native int watch(long stream,String id,String model,VideoSink sink);
    private static final ExecutorService worker=Executors.newSingleThreadExecutor();
    private static final int BG=0xff0c1218,PANEL=0xff1a2832,FG=0xfff0f7fa,MUTED=0xffacbdca,MINT=0xff50e1bc;
    private static final int FORM=0,CODE=1,LIST=2,VIDEO=3,WAIT=4;
    private int screen,channel;
    private boolean id,remember,emailMode=true,foreground,offlineDemo;
    private long ticket,lastSync;
    private final Runnable autoSync=this::syncIfDue;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private SharedPreferences prefs;
    private Vault vault;
    private JSONArray cameras=new JSONArray();
    private VideoSink sink;
    private TextView overlay;
    private SurfaceView video;
    private String lastEmail="";
    private String t(String en,String ind) { return id?ind:en; }
    private int dp(int v) { return Math.round(getResources().getDisplayMetrics().density*v); }

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        getWindow().setStatusBarColor(BG);
        getWindow().setNavigationBarColor(BG);
        prefs=getSharedPreferences("options",MODE_PRIVATE);
        id=prefs.getBoolean("id",false);
        vault=new Vault(this);
        operation(4,"","");
    }

    private LinearLayout box(boolean row) {
        LinearLayout l=new LinearLayout(this);
        l.setOrientation(row?LinearLayout.HORIZONTAL:LinearLayout.VERTICAL);
        l.setGravity(row?Gravity.CENTER_VERTICAL:Gravity.CENTER_HORIZONTAL);
        return l;
    }
    private LinearLayout page(int mode) {
        screen=mode;
        LinearLayout l=box(false);
        l.setBackgroundColor(BG);
        l.setPadding(dp(44),dp(20),dp(44),dp(20));
        setContentView(l);
        return l;
    }
    private TextView text(String label,int size,int colour) {
        TextView v=new TextView(this);
        v.setText(label);
        v.setTextSize(size);
        v.setTextColor(colour);
        v.setGravity(Gravity.CENTER_VERTICAL);
        v.setPadding(dp(10),dp(4),dp(10),dp(4));
        return v;
    }
    private GradientDrawable bg(int colour) {
        GradientDrawable d=new GradientDrawable();
        d.setColor(colour);
        d.setCornerRadius(dp(9));
        return d;
    }
    private TextView action(String label,View.OnClickListener handler) {
        TextView b=text(label,16,FG);
        b.setMinHeight(dp(43));
        b.setMinWidth(dp(92));
        b.setGravity(Gravity.CENTER);
        b.setFocusable(true);
        b.setClickable(true);
        b.setTypeface(Typeface.DEFAULT_BOLD);
        b.setBackground(bg(PANEL));
        b.setOnClickListener(handler);
        b.setOnFocusChangeListener((v,f)->{
            b.setBackground(bg(f?MINT:PANEL));
            b.setTextColor(f?BG:FG);
        });
        return b;
    }
    private void add(LinearLayout l,View v,int w,int h,float weight) {
        LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(w,h,weight);
        p.setMargins(dp(4),dp(4),dp(4),dp(4));
        l.addView(v,p);
    }
    private TextView logo() {
        TextView v=text("WinTapo TV",25,MINT);
        v.setTypeface(Typeface.DEFAULT_BOLD);
        return v;
    }
    private void language() {
        id=!id;
        prefs.edit().putBoolean("id",id).apply();
        if(screen==LIST) catalogue("");
        else form(screen==CODE,"");
    }
    private void scheduleSync() {
        ui.removeCallbacks(autoSync);
        if(foreground && screen==LIST)
            ui.postDelayed(autoSync,Math.max(0,300000L-(SystemClock.elapsedRealtime()-lastSync)));
    }
    private void syncIfDue() {
        if(!foreground || screen!=LIST)return;
        final long started=SystemClock.elapsedRealtime();
        lastSync=started;
        worker.execute(()->{
            JSONArray updated=null;
            try {
                JSONObject result=new JSONObject(request(5,"",""));
                updated=result.optJSONArray("cameras");
            } catch(Exception ignored) {}
            final JSONArray rows=updated;
            post(()->{
                if(screen!=LIST || lastSync!=started)return;
                if(rows!=null && !rows.toString().equals(cameras.toString())) {
                    updateCameras(rows);
                    catalogue("");
                } else scheduleSync();
            });
        });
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
        lastSync=SystemClock.elapsedRealtime();
    }
    private EditText field(String hint,int type) {
        EditText e=new EditText(this);
        e.setSingleLine(true);
        e.setInputType(type);
        e.setHint(hint);
        e.setTextSize(17);
        e.setHintTextColor(MUTED);
        e.setTextColor(FG);
        e.setSaveEnabled(false);
        e.setImeOptions(android.view.inputmethod.EditorInfo.IME_FLAG_NO_EXTRACT_UI);
        return e;
    }

    private void form(boolean code,String message) {
        LinearLayout p=page(code?CODE:FORM);
        LinearLayout head=box(true);
        add(head,logo(),0,-2,1);
        add(head,action(t("Bahasa Indonesia","English (UK)"),v->language()),-2,-2,0);
        add(p,head,-1,-2,0);
        ScrollView scroll=new ScrollView(this);
        add(p,scroll,dp(480),0,1);
        LinearLayout form=box(false);
        scroll.addView(form);
        String title=code?(emailMode?t("Check your email","Periksa email"):t("Check the Tapo app","Periksa aplikasi Tapo")):t("Sign in with TP-Link ID","Masuk dengan TP-Link ID");
        add(form,text(title,22,FG),-1,-2,0);
        if(!message.isEmpty()) add(form,text(message,15,0xffffc57b),-1,-2,0);
        EditText email=field("TP-Link ID",InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS);
        email.setText(lastEmail);
        if(!code) add(form,email,-1,dp(48),0);
        EditText secret=field(code?t("Verification code","Kode verifikasi"):t("Password","Kata sandi"),
            code?InputType.TYPE_CLASS_NUMBER|InputType.TYPE_NUMBER_VARIATION_PASSWORD:
                InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_PASSWORD);
        add(form,secret,-1,dp(48),0);
        if(!code) {
            LinearLayout choice=box(true);
            TextView mode=action("",null);
            Runnable label=()->mode.setText(emailMode?"2FA  ·  Email":t("2FA  ·  Tapo app","2FA  ·  Aplikasi Tapo"));
            label.run();
            mode.setOnClickListener(v->{ emailMode=!emailMode; label.run(); });
            add(choice,mode,0,-2,1);
            CheckBox save=new CheckBox(this);
            save.setText(t("Stay signed in","Ingat sesi"));
            save.setTextColor(FG);
            save.setChecked(remember);
            save.setOnCheckedChangeListener((v,on)->remember=on);
            add(choice,save,0,-2,1);
            add(form,choice,-1,-2,0);
        }
        TextView submit=action(code?t("Verify","Verifikasi"):t("Sign in","Masuk"),v->{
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
        add(form,action(code?t("Back","Kembali"):t("Try offline demo","Coba demo offline"),v->{
            if(code) form(false,""); else showVideo(true);
        }),-1,-2,0);
        if(code) secret.requestFocus(); else email.requestFocus();
    }

    private void operation(int op,String arg,String secret) {
        ui.removeCallbacks(autoSync);
        LinearLayout p=page(WAIT);
        p.setGravity(Gravity.CENTER);
        p.addView(logo());
        p.addView(text(t("Please wait…","Mohon tunggu…"),17,MUTED));
        final boolean persist=remember;
        if(op==5) lastSync=SystemClock.elapsedRealtime();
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
                post(()->form(false,t("Session storage unavailable. Check TV settings.","Sesi tidak tersedia. Periksa setelan TV.")));
            }
        });
    }
    private void post(Runnable r) {
        ui.post(()->{if(!isFinishing()&&!isDestroyed()) r.run();});
    }
    private void catalogue(String note) {
        stopVideo();
        LinearLayout p=page(LIST);
        scheduleSync();
        LinearLayout top=box(true);
        add(top,logo(),0,-2,1);
        TextView sync=action(t("Sync","Sinkron"),v->operation(5,"",""));
        add(top,sync,-2,-2,0);
        add(top,action(t("Bahasa Indonesia","English (UK)"),v->language()),-2,-2,0);
        add(top,action(t("Sign out","Keluar"),v->new AlertDialog.Builder(this)
            .setMessage(t("Remove this TV's saved session?","Hapus sesi tersimpan di TV ini?"))
            .setNegativeButton(t("Cancel","Batal"),null)
            .setPositiveButton(t("Sign out","Keluar"),(d,x)->{cameras=new JSONArray();remember=false;channel=0;operation(0,"","");}).show()),-2,-2,0);
        add(p,top,-1,-2,0);
        String hint=note.isEmpty()?t("Cameras  ·  Select a camera with OK  ·  One SD feed at a time","Kamera  ·  Pilih kamera dengan OK  ·  Satu video SD"):note;
        add(p,text(hint,15,note.isEmpty()?MUTED:0xffffc57b),-1,-2,0);
        if(cameras.length()==0) {
            p.addView(text(t("Pair a camera in Tapo, then choose Sync.","Tambahkan kamera di Tapo, lalu pilih Sinkron."),18,FG));
            sync.requestFocus();
            return;
        }
        channel=Math.min(channel,cameras.length()-1);
        ListView list=new ListView(this);
        list.setDividerHeight(dp(5));
        list.setSelector(bg(0xff165345));
        list.setDrawSelectorOnTop(false);
        list.setAdapter(new BaseAdapter() {
            public int getCount(){return cameras.length();}
            public Object getItem(int i){return cameras.optJSONObject(i);}
            public long getItemId(int i){return i;}
            public View getView(int i,View recycled,ViewGroup parent) {
                TextView row=recycled==null?text("",18,FG):(TextView)recycled;
                JSONObject c=cameras.optJSONObject(i);
                String status=c.isNull("online")?"":c.optBoolean("online")?"Online":"Offline";
                row.setSingleLine(true);
                row.setEllipsize(android.text.TextUtils.TruncateAt.END);
                row.setMinHeight(dp(58));
                row.setText("   "+(i+1)+"     "+c.optString("name")+"    ·    "+c.optString("model")+"    "+status+
                    (c.optBoolean("shared")?t("    Shared","    Dibagikan"):""));
                return row;
            }
        });
        list.setOnItemClickListener((v,row,i,k)->{channel=i;showVideo(false);});
        list.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener(){
            public void onNothingSelected(AdapterView<?> a){}
            public void onItemSelected(AdapterView<?> a,View v,int i,long k){channel=i;}
        });
        add(p,list,-1,0,1);
        int selected=channel;
        list.requestFocus();
        list.setSelection(selected);
    }

    private void showVideo(boolean demo) {
        ui.removeCallbacks(autoSync);
        offlineDemo=demo;
        screen=VIDEO;
        FrameLayout frame=new FrameLayout(this);
        frame.setBackgroundColor(Color.BLACK);
        video=new SurfaceView(this);
        frame.addView(video,new FrameLayout.LayoutParams(-1,-1));
        overlay=text("",18,FG);
        overlay.setGravity(Gravity.CENTER);
        overlay.setBackgroundColor(0xc0101b21);
        frame.addView(overlay,new FrameLayout.LayoutParams(-1,dp(64),Gravity.BOTTOM));
        video.getHolder().addCallback(new SurfaceHolder.Callback(){
            public void surfaceCreated(SurfaceHolder h){if(video!=null && video.getHolder()==h) startVideo();}
            public void surfaceChanged(SurfaceHolder h,int f,int w,int height){}
            public void surfaceDestroyed(SurfaceHolder h){if(video!=null && video.getHolder()==h) cancel();}
        });
        setContentView(frame);
    }
    private void cancel() {
        ticket=selectStream(0);
        if(sink!=null) { sink.stopped=true; sink=null; }
        getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
    }
    private void stopVideo() {
        if(video==null) return;
        cancel();
        video=null;
    }
    private void startVideo() {
        if(!foreground||screen!=VIDEO||video==null||!video.getHolder().getSurface().isValid())return;
        cancel();
        final boolean demo=offlineDemo;
        final JSONObject camera=demo?null:cameras.optJSONObject(channel);
        final String title=demo?t("Offline demo","Demo offline"):camera.optString("name");
        long current=selectStream(1);
        ticket=current;
        overlay.setVisibility(View.VISIBLE);
        overlay.setLayoutParams(new FrameLayout.LayoutParams(-1,-1));
        overlay.setBackgroundColor(BG);
        overlay.setText(title+t("   ·   Connecting…","   ·   Menghubungkan…"));
        VideoSink target=new VideoSink(video.getHolder().getSurface(),()->post(()->{
            if(current!=ticket)return;
            getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            overlay.setLayoutParams(new FrameLayout.LayoutParams(-1,dp(64),Gravity.BOTTOM));
            overlay.setBackgroundColor(0xc0101b21);
            overlay.setText(title+(demo?"    ·    DEMO":t("    ·    SD    ·    ◀  Switch  ▶","    ·    SD    ·    ◀  Ganti  ▶"))+
                t("    ·    Back to exit","    ·    Kembali untuk keluar"));
            ui.postDelayed(()->{if(current==ticket)overlay.setVisibility(View.GONE);},3200);
        }));
        sink=target;
        worker.execute(()->{
            if(target.stopped)return;
            try(VideoSink resource=target) {
                int error=demo?demo(resource):watch(current,camera.optString("id"),camera.optString("model"),resource);
                if(error!=0) post(()->{
                    if(current!=ticket)return;
                    cancel();
                    overlay.setVisibility(View.VISIBLE);
                    overlay.setLayoutParams(new FrameLayout.LayoutParams(-1,-1));
                    overlay.setBackgroundColor(BG);
                    overlay.setText((error==2?t("Unsupported video","Video tidak didukung"):t("Stream interrupted","Video terputus"))+
                        t("    ·    OK to retry    ·    Back","    ·    OK untuk mencoba lagi    ·    Kembali"));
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
            if(k==KeyEvent.KEYCODE_DPAD_CENTER||k==KeyEvent.KEYCODE_ENTER) {
                if(e.getRepeatCount()==0 && sink==null) startVideo();
                return true;
            }
            if(!offlineDemo&&(k==KeyEvent.KEYCODE_DPAD_LEFT||k==KeyEvent.KEYCODE_DPAD_RIGHT)) {
                if(e.getRepeatCount()==0 && cameras.length()>1) {
                    int step=k==KeyEvent.KEYCODE_DPAD_LEFT?-1:1;
                    channel=(channel+step+cameras.length())%cameras.length();
                    startVideo();
                }
                return true;
            }
        }
        return super.onKeyDown(k,e);
    }
    @Override public void onBackPressed() {
        if(screen==VIDEO) {
            stopVideo();
            if(offlineDemo) form(false,""); else catalogue("");
        } else if(screen==CODE) form(false,"");
        else super.onBackPressed();
    }
    @Override protected void onResume() {
        super.onResume();
        foreground=true;
        if(screen==VIDEO) startVideo();
        else scheduleSync();
    }
    @Override protected void onPause() {
        foreground=false;
        ui.removeCallbacks(autoSync);
        if(screen==VIDEO) cancel();
        super.onPause();
    }
    @Override protected void onDestroy() {stopVideo(); ui.removeCallbacksAndMessages(null); super.onDestroy();}
}
