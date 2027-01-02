package io.wintapo.tv;

import android.app.Activity;
import android.app.Dialog;
import android.content.res.AssetManager;
import android.content.res.Configuration;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.Looper;
import android.os.SystemClock;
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
    static native int watch(long stream,String id,String model,VideoSink sink,boolean hd);
    static native long selectPreview(int slot);
    static native void stopPreview(long stream);
    private static native void listen(long stream);
    private static final ExecutorService worker=Executors.newSingleThreadExecutor();
    private static final ExecutorService ioWorker=Executors.newSingleThreadExecutor();
    // App surfaces follow the Windows palette. Video overlays always use dark
    // tokens for contrast, including when the phone uses the light theme.
    protected int BG,SURF_LOW,SURF_MED,SURF_HIGH,OUTLINE,FG,MUTED,MINT,MINT_CONT,ON_MINT_CONT,WARN;
    protected static final int ERR_CONT=0xff8c1d18,ON_ERR_CONT=0xffffdad6;
    protected Typeface regular,strong;
    protected boolean light;
    private Screen screen=WAIT;
    protected int channel;
    private boolean id,remember,emailMode=true;
    protected boolean foreground;
    protected boolean offlineDemo,paused,osdVisible,playingReady,hd;
    private long ticket;
    private int frameHeight;
    private final Runnable hideOsd=this::dismissOsd;
    private final Runnable recTick=this::updateStatusBadge;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private HandlerThread copyThread;
    private Handler copyHandler;
    protected SharedPreferences prefs;
    private Vault vault;
    protected JSONArray cameras=new JSONArray();
    private VideoSink sink;
    protected SurfaceView video;
    protected final VideoZoom zoom=new VideoZoom();
    private boolean remoteZoom,adjustZoom;
    private TextView zoomHint;
    private final Runnable hideZoomHint=()->{if(zoomHint!=null) zoomHint.setVisibility(View.GONE);};
    protected LinearLayout badgeStack,osdBar;
    protected TextView statusBadge,titleBadge,stateCard,pauseBtn,recordBtn,prevBtn,nextBtn;
    private String lastEmail="",currentTitle="";
    protected String t(String en,String ind) { return id?ind:en; }
    protected int dp(int v) { return Math.round(getResources().getDisplayMetrics().density*v); }
    protected boolean phone() { return false; }
    protected void display(View root,boolean detail) { setContentView(root); }
    protected void onPicture(int width,int height) {
        if(video==null || width<=0 || height<=0) return;
        View parent=(View)video.getParent();
        if(parent.getWidth()==0 || parent.getHeight()==0) return;
        double scale=Math.min((double)parent.getWidth()/width,(double)parent.getHeight()/height);
        FrameLayout.LayoutParams lp=(FrameLayout.LayoutParams)video.getLayoutParams();
        lp.width=(int)Math.round(width*scale);
        lp.height=(int)Math.round(height*scale);
        video.setLayoutParams(lp);
    }
    protected void onSound(byte[] data,boolean mulaw) {}
    protected void stopSound() {}
    protected void listenToCamera(boolean on) { listen(on && playingReady?ticket:0); }
    protected void leaveCatalogue() {}
    protected void resetCatalogue() {}
    protected String accountScope="";
    protected String catalogueScope(String login,JSONObject session) { return ""; }
    protected JSONArray orderCameras(JSONArray rows) { return rows; }
    protected void openDemo() { showVideo(true); }
    protected void cameraChanged(JSONObject camera) {}
    protected void transportChanged(boolean recording) {}

    private boolean useLight() {
        if(!phone()) return false;
        int mode=prefs.getInt("theme",0);
        return mode==2 || (mode==0 && (getResources().getConfiguration().uiMode &
            Configuration.UI_MODE_NIGHT_MASK)==Configuration.UI_MODE_NIGHT_NO);
    }
    private void palette(boolean day) {
        light=day;
        BG=day?0xfff4faf7:0xff0e1413;
        SURF_LOW=day?0xffeaf2ee:0xff151c1b;
        SURF_MED=day?0xffe1ece7:0xff1b2322;
        SURF_HIGH=day?0xffd5e3dc:0xff263733;
        OUTLINE=day?0xffc2d1cb:0xff33433e;
        FG=day?0xff161d1b:0xffe3ebe8;
        MUTED=day?0xff475550:0xffa4b5af;
        MINT=day?0xff006b53:0xff63dfb7;
        MINT_CONT=day?0xff8ff4d1:0xff06523f;
        ON_MINT_CONT=day?0xff002117:0xffa6f5d8;
        WARN=day?0xff783200:0xffffc57b;
    }
    @Override public void onConfigurationChanged(Configuration config) {
        super.onConfigurationChanged(config);
        if(screen==LIST && light!=useLight()) catalogue("");
    }

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        prefs=getSharedPreferences("options",MODE_PRIVATE);
        regular=Typeface.createFromAsset(getAssets(),"GoogleSansFlex-Regular.ttf");
        strong=Typeface.createFromAsset(getAssets(),"GoogleSansFlex-SemiBold.ttf");
        palette(useLight());
        getWindow().setStatusBarColor(BG);
        getWindow().setNavigationBarColor(BG);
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
        if(screen==LIST) leaveCatalogue();
        palette(useLight());
        screen=mode;
        LinearLayout l=box(false);
        l.setBackgroundColor(BG);
        int side=dp(phone()?12:44),vert=dp(phone()?10:24);
        l.setPadding(side,vert,side,vert);
        display(l,screen.parent(offlineDemo,phone())!=null);
        return l;
    }
    protected TextView text(String label,int size,int colour) {
        TextView v=new TextView(this);
        v.setTypeface(regular);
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
        b.setTypeface(strong);
        b.setAccessibilityDelegate(new View.AccessibilityDelegate(){
            @Override public void onInitializeAccessibilityNodeInfo(View v,android.view.accessibility.AccessibilityNodeInfo info) {
                super.onInitializeAccessibilityNodeInfo(v,info);
                info.setClassName(Button.class.getName());
            }
        });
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
    protected void add(LinearLayout l,View v,int w,int h,float weight) {
        LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(w,h,weight);
        p.setMargins(dp(5),dp(4),dp(5),dp(4));
        l.addView(v,p);
    }
    protected TextView logo() {
        TextView v=text(phone()?"WinTapo":"WinTapo TV",25,MINT);
        v.setTypeface(strong);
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
        e.setTypeface(regular);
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
        if(offlineDemo) {
            offlineDemo=false;
            cameras=new JSONArray();
            channel=0;
            resetCatalogue();
        }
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
        heading.setTypeface(strong);
        add(form,heading,-1,-2,0);
        if(!message.isEmpty()) add(form,text(message,15,WARN),-1,-2,0);
        EditText email=field("TP-Link ID",InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS);
        email.setText(lastEmail);
        email.setMinHeight(dp(52));
        if(!code) add(form,email,-1,-2,0);
        EditText secret=field(code?t("Verification code","Kode verifikasi"):t("Password","Kata sandi"),
            code?InputType.TYPE_CLASS_NUMBER|InputType.TYPE_NUMBER_VARIATION_PASSWORD:
                InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_PASSWORD);
        secret.setMinHeight(dp(52));
        add(form,secret,-1,-2,0);
        if(!code) {
            LinearLayout choice=box(!phone());
            TextView mode=pillButton("",false,null);
            Runnable label=()->mode.setText(emailMode?"2FA  ·  Email":t("2FA  ·  Tapo app","2FA  ·  Aplikasi Tapo"));
            label.run();
            mode.setOnClickListener(v->{ emailMode=!emailMode; label.run(); });
            add(choice,mode,phone()?-1:0,-2,phone()?0:1);
            CheckBox save=new CheckBox(this);
            save.setTypeface(regular);
            save.setButtonTintList(android.content.res.ColorStateList.valueOf(MINT));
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
            if(code) form(false,""); else openDemo();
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
                // Retain a phone's opaque layout scope inside the already
                // encrypted session. Older session JSON remains readable.
                JSONObject session=phone() && op!=5 ? new JSONObject(op==4?s:o.getString("session")) : null;
                final String scope=session==null?null:catalogueScope(arg,session);
                String warning="";
                if(op>=1 && op<=3) {
                    try {
                        vault.delete();
                        if(persist) vault.save(session==null?o.getString("session"):
                            session.put("wintapo_order_scope",scope).toString());
                    } catch(Exception ex) { warning=t("Check storage. Session preference could not be saved.","Periksa penyimpanan. Pilihan sesi gagal disimpan."); }
                }
                final JSONArray rows=o.getJSONArray("cameras");
                final String note=warning;
                post(()->{
                    lastEmail="";
                    if(scope!=null) accountScope=scope;
                    updateCameras(orderCameras(rows));
                    catalogue(note);
                });
            } catch(Exception ex) {
                post(()->form(false,t("Session storage unavailable. Check device settings.","Sesi tidak tersedia. Periksa setelan perangkat.")));
            }
        });
    }
    private void post(Runnable r) {
        ui.post(()->{if(!isFinishing()&&!isDestroyed()) r.run();});
    }

    // A native dialog keeps D-pad, Back and screen-reader behaviour. Every
    // control inside it uses the same bundled typography as the catalogue.
    protected Dialog sheet(String heading) {
        Dialog d=new Dialog(this);
        d.requestWindowFeature(Window.FEATURE_NO_TITLE);
        d.setCanceledOnTouchOutside(true);
        ScrollView scroll=new ScrollView(this);
        scroll.setBackground(pillBg(SURF_LOW,28,OUTLINE,1));
        LinearLayout body=box(false);
        body.setId(android.R.id.list);
        body.setPadding(dp(15),dp(14),dp(15),dp(14));
        TextView title=text(heading,22,FG);
        title.setTypeface(strong);
        if(Build.VERSION.SDK_INT>=28) title.setAccessibilityHeading(true);
        add(body,title,-1,-2,0);
        scroll.addView(body);
        d.setContentView(scroll);
        Window window=d.getWindow();
        window.setBackgroundDrawable(new android.graphics.drawable.ColorDrawable(Color.TRANSPARENT));
        window.setLayout(dp(Math.min(420,getResources().getConfiguration().screenWidthDp-24)),-2);
        window.setGravity(phone()?Gravity.BOTTOM|Gravity.CENTER_HORIZONTAL:Gravity.CENTER);
        window.setDimAmount(.52f);
        return d;
    }
    protected TextView action(Dialog d,String label,boolean selected,Runnable run) {
        LinearLayout body=d.findViewById(android.R.id.list);
        TextView b=pillButton(label,selected,v->{ d.dismiss(); run.run(); });
        b.setSelected(selected);
        add(body,b,-1,-2,0);
        return b;
    }
    protected void settings() {
        Dialog d=sheet(t("Settings","Setelan"));
        LinearLayout body=d.findViewById(android.R.id.list);
        if(!offlineDemo) action(d,t("Refresh camera list","Perbarui daftar kamera"),false,()->operation(5,"",""));
        action(d,t("Language  ·  Bahasa Indonesia","Bahasa  ·  English"),false,this::language);
        if(phone()) {
            int mode=prefs.getInt("theme",0);
            String[] labels={t("System","Sistem"),t("Dark","Gelap"),t("Light","Terang")};
            action(d,t("Theme  ·  ","Tema  ·  ")+labels[mode],false,()->{
                Dialog theme=sheet(t("Theme","Tema"));
                for(int i=0;i<labels.length;i++) {
                    int value=i;
                    action(theme,(i==mode?"✓  ":"")+labels[i],i==mode,()->{
                        prefs.edit().putInt("theme",value).apply();
                        if(light!=useLight()) catalogue("");
                    });
                }
                action(theme,t("Cancel","Batal"),false,this::settings);
                theme.show();
            });
        }
        if(offlineDemo) action(d,t("Exit demo","Keluar dari demo"),false,()->form(false,""));
        else action(d,t("Sign out","Keluar"),false,()->{
            Dialog ask=sheet(t("Sign out of WinTapo?","Keluar dari WinTapo?"));
            add(ask.findViewById(android.R.id.list), text(t("This removes the saved session on this device.","Sesi tersimpan di perangkat ini akan dihapus."),15,MUTED),-1,-2,0);
            action(ask,t("Cancel","Batal"),true,()->{});
            action(ask,t("Sign out","Keluar"),false,()->{
                cameras=new JSONArray();
                accountScope="";
                remember=false;
                channel=0;
                resetCatalogue();
                operation(0,"","");
            });
            ask.show();
        });
        if(Build.VERSION.SDK_INT<29) {
            add(body,text(t("Captures are in the app’s Download/WinTapo folder. Copy them elsewhere before uninstalling.",
                "Hasil tangkapan ada di folder Download/WinTapo milik aplikasi. Salin dulu sebelum menghapus aplikasi."),14,MUTED),-1,-2,0);
        }
        add(body,text("WinTapo 0.6.0  ·  ganTech",13,MUTED),-1,-2,0);
        action(d,t("Done","Selesai"),true,()->{});
        d.show();
    }
    protected String modelLabel(JSONObject camera) {
        String model="Model "+camera.optString("model_name",camera.optString("model","Tapo"));
        if(camera.isNull("hardware_version")) return model;
        String version=camera.optString("hardware_version");
        return version.isEmpty()?model:model+t(" - Hardware version "," - Versi perangkat keras ")+version;
    }
    protected void catalogue(String note) {
        stopVideo();
        channel=Math.max(0,Math.min(channel,cameras.length()-1));
        LinearLayout p=page(LIST);
        renderCatalogue(p,note);
    }
    protected void renderCatalogue(LinearLayout p,String note) {
        LinearLayout top=box(true);
        add(top,logo(),0,-2,1);
        TextView options=pillButton(t("Settings","Setelan"),false,v->settings());
        add(top,options,-2,-2,0);
        add(p,top,-1,-2,0);
        String hint=note.isEmpty()?t("Select a camera with OK  ·  One SD feed at a time (1 GB RAM mode)","Pilih kamera dengan OK  ·  Satu video SD aktif (mode RAM 1 GB)"):note;
        TextView sub=text(hint,14,note.isEmpty()?MUTED:WARN);
        add(p,sub,-1,-2,0);
        if(cameras.length()==0) {
            p.addView(text(t("Pair a camera in Tapo, then refresh the list in Settings.","Tambahkan kamera di Tapo, lalu segarkan daftar di Setelan."),18,FG));
            options.requestFocus();
            return;
        }
        GridView grid=new GridView(this);
        grid.setNumColumns(3);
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
                    name.setTypeface(strong);
                    name.setLines(2);
                    name.setEllipsize(TextUtils.TruncateAt.END);
                    name.setPadding(0,0,0,dp(4));
                    TextView meta=text("",13,MUTED);
                    meta.setLines(2);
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
                meta.setText(modelLabel(c)+(c.optBoolean("shared")?t("  ·  Shared","  ·  Dibagikan"):""));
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
        grid.requestFocus();
        grid.setSelection(selected);
    }

    private void styleCard(View card,boolean focused) {
        card.setBackground(pillBg(focused?MINT_CONT:SURF_MED,18,focused?MINT:OUTLINE,focused?3:1));
        if(card instanceof LinearLayout) {
            LinearLayout l=(LinearLayout)card;
            if(l.getChildCount()>=2) {
                ((TextView)l.getChildAt(0)).setTextColor(focused?ON_MINT_CONT:FG);
                ((TextView)l.getChildAt(1)).setTextColor(focused?0xffcbf7e6:MUTED);
            }
        }
        card.animate().scaleX(focused?1.03f:1f).scaleY(focused?1.03f:1f).setDuration(110).start();
    }

    protected FrameLayout playerFrame() { return new FrameLayout(this); }
    protected void showVideo(boolean demo) {
        if(screen==LIST) leaveCatalogue();
        palette(false);
        offlineDemo=demo;
        hd=false;
        paused=false;
        playingReady=false;
        osdVisible=false;
        screen=VIDEO;
        FrameLayout frame=playerFrame();
        frame.setBackgroundColor(Color.BLACK);
        video=new SurfaceView(this);
        frame.addView(video,new FrameLayout.LayoutParams(-1,-1,Gravity.CENTER));
        // Transform only the display surface. PixelCopy and the recorder
        // continue to use the unmodified source, as on the desktop.
        video.addOnLayoutChangeListener((v,l,t,r,b,ol,ot,or,ob)->{if(v==video) applyZoom();});
        frame.addOnLayoutChangeListener((v,l,t,r,b,ol,ot,or,ob)->{if(video!=null && video.getParent()==v) applyZoom();});

        // Top-right stacked pills keep the camera's top-left date/time OSD unobstructed.
        badgeStack=box(false);
        badgeStack.setGravity(Gravity.END);
        statusBadge=text("",13,FG);
        statusBadge.setTypeface(strong);
        statusBadge.setPadding(dp(12),dp(5),dp(12),dp(5));
        titleBadge=text("",12,FG);
        titleBadge.setSingleLine(true);
        titleBadge.setEllipsize(TextUtils.TruncateAt.END);
        titleBadge.setMaxWidth(dp(phone()?210:360));
        titleBadge.setPadding(dp(11),dp(4),dp(11),dp(4));
        titleBadge.setBackground(pillBg(0xb80e1413,12,0x33ffffff,1));
        // The camera name may be much shorter than LIVE, resolution or REC.
        // Measure both pills independently instead of sizing status to the title.
        badgeStack.addView(statusBadge,new LinearLayout.LayoutParams(-2,-2));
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
        boolean multi=cameras.length()>1;
        prevBtn.setVisibility(multi?View.VISIBLE:View.GONE);
        nextBtn.setVisibility(multi?View.VISIBLE:View.GONE);
        osdBar.setVisibility(View.GONE);
        video.getHolder().addCallback(new SurfaceHolder.Callback(){
            public void surfaceCreated(SurfaceHolder h){if(video!=null && video.getHolder()==h && !paused) startVideo();}
            public void surfaceChanged(SurfaceHolder h,int f,int w,int height){}
            public void surfaceDestroyed(SurfaceHolder h){if(video!=null && video.getHolder()==h) { finalizeRecording(); cancel(); }}
        });
        display(frame,screen.parent(offlineDemo,phone())!=null);
    }

    protected void addControls(FrameLayout frame,TextView shotBtn,TextView backBtn) {
        TextView zoomBtn=pillButton("Zoom",false,v->enterZoom());
        for(TextView btn:new TextView[]{prevBtn,pauseBtn,shotBtn,recordBtn,zoomBtn,nextBtn,backBtn}) {
            btn.setMinWidth(dp(68));
            btn.setPadding(dp(12),dp(8),dp(12),dp(8));
            btn.setMaxLines(1);
            if(getResources().getConfiguration().screenWidthDp<800) {
                btn.setTextSize(13);
                btn.setPadding(dp(8),dp(8),dp(8),dp(8));
            }
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-2,-2);
            lp.setMargins(dp(4),0,dp(4),0);
            osdBar.addView(btn,lp);
        }
        FrameLayout.LayoutParams op=new FrameLayout.LayoutParams(-2,-2,Gravity.BOTTOM|Gravity.CENTER_HORIZONTAL);
        op.bottomMargin=dp(24);
        frame.addView(osdBar,op);
        zoomHint=text("",15,FG);
        zoomHint.setGravity(Gravity.CENTER);
        zoomHint.setTypeface(strong);
        zoomHint.setPadding(dp(18),dp(12),dp(18),dp(12));
        zoomHint.setBackground(pillBg(0xee142722,24,MINT,1));
        zoomHint.setVisibility(View.GONE);
        FrameLayout.LayoutParams hp=new FrameLayout.LayoutParams(-2,-2,Gravity.BOTTOM|Gravity.CENTER_HORIZONTAL);
        hp.setMargins(dp(18),0,dp(18),dp(24));
        frame.addView(zoomHint,hp);
    }

    protected void applyZoom() {
        if(video==null || !(video.getParent() instanceof View)) return;
        View parent=(View)video.getParent();
        zoom.size(video.getWidth(),video.getHeight(),parent.getWidth(),parent.getHeight());
        video.setScaleX(zoom.scale());
        video.setScaleY(zoom.scale());
        video.setTranslationX(zoom.x());
        video.setTranslationY(zoom.y());
    }
    private void enterZoom() {
        if(!playingReady || video==null || paused) {
            Toast.makeText(this,t("Wait for live video first.","Tunggu video tampil dulu."),Toast.LENGTH_SHORT).show();
            return;
        }
        ui.removeCallbacks(hideOsd);
        osdVisible=false;
        osdBar.setVisibility(View.GONE);
        remoteZoom=true;
        adjustZoom=false;
        View parent=(View)video.getParent();
        zoom.set(2f,parent.getWidth()*.5f,parent.getHeight()*.5f);
        updateRemoteZoom();
    }
    private void updateRemoteZoom() {
        applyZoom();
        ui.removeCallbacks(hideZoomHint);
        String help=adjustZoom?
            t("Left / right  ±10%    ·    OK  Pan    ·    Back  Reset",
              "Kiri / kanan  ±10%    ·    OK  Geser    ·    Kembali  Reset"):
            t("Arrows  Pan    ·    OK  Zoom    ·    Back  Reset",
              "Panah  Geser    ·    OK  Zoom    ·    Kembali  Reset");
        zoomHint.setText(zoom.percent()+"%    ·    "+help);
        zoomHint.setVisibility(View.VISIBLE);
        if(!adjustZoom) ui.postDelayed(hideZoomHint,4000);
    }
    private void resetZoom() {
        remoteZoom=adjustZoom=false;
        ui.removeCallbacks(hideZoomHint);
        if(zoomHint!=null) zoomHint.setVisibility(View.GONE);
        zoom.reset();
        applyZoom();
    }
    // Consume both halves of each remote key while zoom is active, before
    // a previously focused transport control can act on the same event.
    @Override public boolean dispatchKeyEvent(KeyEvent event) {
        if(remoteZoom && screen==VIDEO && video!=null) {
            int key=event.getKeyCode();
            boolean back=key==KeyEvent.KEYCODE_BACK;
            boolean ok=key==KeyEvent.KEYCODE_DPAD_CENTER || key==KeyEvent.KEYCODE_ENTER;
            int dx=key==KeyEvent.KEYCODE_DPAD_LEFT?-1:key==KeyEvent.KEYCODE_DPAD_RIGHT?1:0;
            int dy=key==KeyEvent.KEYCODE_DPAD_UP?-1:key==KeyEvent.KEYCODE_DPAD_DOWN?1:0;
            int delta=key==KeyEvent.KEYCODE_ZOOM_IN?1:key==KeyEvent.KEYCODE_ZOOM_OUT?-1:0;
            if(back || ok || dx!=0 || dy!=0 || delta!=0) {
                if(back) {
                    if(event.getAction()==KeyEvent.ACTION_UP && !event.isCanceled()) resetZoom();
                } else if(event.getAction()==KeyEvent.ACTION_DOWN) {
                    if(ok) {
                        if(event.getRepeatCount()!=0) return true;
                        adjustZoom=!adjustZoom;
                        if(!adjustZoom && !zoom.active()) { resetZoom(); return true; }
                    } else if(delta!=0) zoom.step(delta);
                    else if(adjustZoom) zoom.step(dx!=0?dx:-dy);
                    else zoom.pan(-dx*video.getWidth()*.09f,-dy*video.getHeight()*.09f);
                    updateRemoteZoom();
                }
                return true;
            }
        }
        return super.dispatchKeyEvent(event);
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
        if(cameras.length()<=1) return;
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
        if(phone() && recordBtn!=null) transportChanged(rec);
    }

    private String safeName(String raw) {
        String s=raw.replaceAll("[^A-Za-z0-9_-]+","_").replaceAll("^_+|_+$","");
        if(s.isEmpty()) s="camera";
        return s.length()>32?s.substring(0,32):s;
    }

    private String timestamp() {
        return new SimpleDateFormat("yyyyMMdd_HHmmss_SSS",Locale.US).format(new Date());
    }

    private void saveToDownloads(String fileName,String mime,File srcFile,byte[] bytes) {
        ioWorker.execute(()->{
            String msg;
            try {
                String path=CaptureStore.save(this,fileName,mime,srcFile,bytes);
                msg=t("Saved to ","Tersimpan di ")+path;
            } catch(Exception ex) {
                msg=t("Could not save capture.","Gagal menyimpan hasil tangkapan.");
            } finally {
                if(srcFile!=null) srcFile.delete();
            }
            final String textMsg=msg;
            post(()->Toast.makeText(this,textMsg,Toast.LENGTH_LONG).show());
        });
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
        resetZoom();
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
        zoomHint=null;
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
        final JSONObject camera=cameras.optJSONObject(channel);
        final int scene=phone() && camera!=null?camera.optInt("scene",channel):-1;
        currentTitle=camera==null?t("Offline demo","Demo offline"):camera.optString("name");
        cameraChanged(camera);
        long current=selectStream(1);
        ticket=current;
        stateCard.setVisibility(View.VISIBLE);
        if(phone()) badgeStack.setVisibility(View.GONE);
        stateCard.setText(currentTitle+t("   ·   Connecting…","   ·   Menghubungkan…"));
        boolean multi=cameras.length()>1;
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
                int error=demo?demo(getAssets(),resource,scene):watch(current,camera.optString("id"),camera.optString("model"),resource,requestHd);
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
    static int demo(AssetManager assets,VideoSink target,int scene) {
        try {
            if(scene>=0) {
                byte[][] frames;
                try(DataInputStream input=new DataInputStream(new BufferedInputStream(assets.open("sd.h264pack")))) {
                    frames=DemoFrames.scene(input,scene);
                }
                while(!target.stopped) {
                    for(byte[] frame:frames) {
                        if(target.stopped) return 0;
                        if(!target.onFrame(frame,-1)) return 2;
                        SystemClock.sleep(66);
                    }
                }
                return 0;
            }
            while(!target.stopped) {
                try(DataInputStream in=new DataInputStream(new BufferedInputStream(assets.open("sd.h264pack")))) {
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
        if(remoteZoom) { resetZoom(); return; }
        Screen parent=screen.parent(offlineDemo,phone());
        if(screen==VIDEO) stopVideo();
        if(parent==FORM) form(false,"");
        else if(parent==LIST) catalogue("");
    }

    @Override public void onBackPressed() {
        if(screen.parent(offlineDemo,phone())!=null) backToParent();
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
        leaveCatalogue();
        stopVideo();
        ui.removeCallbacksAndMessages(null);
        if(copyThread!=null) { copyThread.quitSafely(); copyThread=null; copyHandler=null; }
        super.onDestroy();
    }
}
