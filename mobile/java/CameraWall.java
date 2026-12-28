package com.gantech.wintapo.mobile;

import android.app.Dialog;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.graphics.Matrix;
import android.graphics.Rect;
import android.graphics.SurfaceTexture;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.media.MediaCodecInfo;
import android.media.MediaCodecList;
import android.media.MediaFormat;
import android.text.TextUtils;
import android.view.Gravity;
import android.view.TextureView;
import android.view.View;
import android.view.ViewGroup;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import io.wintapo.tv.MainActivity;
import io.wintapo.tv.PreviewStream;
import io.wintapo.tv.VideoZoom;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;
import static com.gantech.wintapo.mobile.WallIcon.Shape.*;

// Only the phone owns a live catalogue. The TV remains an idle D-pad list.
abstract class CameraWall extends MainActivity {
    private final WallState state=new WallState();
    private Dashboard dashboard;
    private int decoderLimit;
    // Match the order of the six synthetic scenes in sd.h264pack. The last
    // two entries reuse the first two scenes to demonstrate paging.
    private static final String[][] ROOMS={
        {"Front gate","Gerbang","C520WS","1.0"},{"Living room","Ruang tamu","C200","3.0"},
        {"Garage","Garasi","C500","1.0"},{"Kitchen","Dapur","C100","5.0"},
        {"Garden","Taman","C500","1.0"},{"Study","Ruang kerja","C200","3.0"},
        {"Porch","Teras","C100","4.0"},{"Lounge","Ruang keluarga","C200","3.0"}
    };

    @Override protected boolean phone() { return true; }
    protected WallIcon icon(WallIcon.Shape shape,int colour,int size) {
        return new WallIcon(shape,colour,dp(size));
    }
    @Override protected TextView logo() {
        TextView logo=super.logo();
        logo.setTextSize(22);
        logo.setCompoundDrawablesRelative(icon(MARK,0xff63dfb7,32),null,null,null);
        logo.setCompoundDrawablePadding(dp(9));
        logo.setPadding(0,0,0,0);
        logo.setTextColor(FG);
        return logo;
    }
    private TextView iconButton(WallIcon.Shape shape,String label,View.OnClickListener action) {
        TextView b=pillButton("",false,action);
        b.setMinWidth(dp(48));
        b.setPadding(dp(13),0,dp(13),0);
        b.setContentDescription(label);
        b.setTooltipText(label);
        b.setCompoundDrawablesRelative(icon(shape,FG,22),null,null,null);
        b.setBackground(pillBg(SURF_HIGH,24,0,0));
        return b;
    }
    private int limit() {
        if(decoderLimit!=0) return decoderLimit;
        decoderLimit=PreviewStream.LIMIT;
        try {
            MediaCodecList list=new MediaCodecList(MediaCodecList.REGULAR_CODECS);
            String decoder=list.findDecoderForFormat(MediaFormat.createVideoFormat("video/avc",640,360));
            for(MediaCodecInfo info:list.getCodecInfos()) {
                if(!info.isEncoder() && info.getName().equals(decoder)) {
                    int n=info.getCapabilitiesForType("video/avc").getMaxSupportedInstances();
                    if(n>0) decoderLimit=WallState.capacity(n);
                    break;
                }
            }
        } catch(RuntimeException badHint) {
            // Some vendor codecs omit capability information. Each tile also
            // handles decoder exhaustion independently at runtime.
        }
        return decoderLimit;
    }
    @Override protected void openDemo() {
        offlineDemo=true;
        channel=0;
        state.reset();
        catalogue("");
    }
    private void reloadDemo() {
        cameras=new JSONArray();
        try {
            for(int i=0;i<ROOMS.length;i++) {
                String[] r=ROOMS[i];
                cameras.put(new JSONObject().put("id","sample-"+i).put("name",t(r[0],r[1]))
                    .put("model",r[2]).put("model_name",r[2]).put("hardware_version",r[3]).put("online",true));
            }
        } catch(JSONException impossible) { throw new IllegalStateException(impossible); }
    }
    @Override protected void renderCatalogue(LinearLayout root,String note) {
        if(offlineDemo) reloadDemo();
        root.setPadding(dp(12),dp(6),dp(12),dp(6));
        state.setSize(prefs.getInt("tiles",6),limit(),channel,cameras.length());
        dashboard=new Dashboard(note);
        root.addView(dashboard,new LinearLayout.LayoutParams(-1,-1));
    }
    @Override protected void leaveCatalogue() {
        if(dashboard==null) return;
        Dashboard old=dashboard;
        dashboard=null;
        old.board.stop();
    }
    @Override protected void resetCatalogue() { state.reset(); }
    @Override protected void onPause() {
        if(dashboard!=null) dashboard.board.stop();
        super.onPause();
    }
    @Override protected void onResume() {
        super.onResume();
        if(dashboard!=null) dashboard.refresh();
    }
    private void changePage(int step) {
        state.move(step,cameras.length());
        channel=state.first;
        catalogue("");
    }
    private void layoutMenu() {
        Dialog d=sheet(t("Cameras per page","Kamera per halaman"));
        for(int size:WallState.SIZES) {
            if(size>state.limit) continue;
            String count=t(size==1?"1 camera":size+" cameras",size+" kamera");
            action(d,(state.size==size?"✓  ":"")+count,state.size==size,()->{
                if(state.size==size) return;
                prefs.edit().putInt("tiles",size).apply();
                catalogue("");
            });
        }
        LinearLayout body=d.findViewById(android.R.id.list);
        add(body,text(t("Previews use SD without sound. Choose fewer cameras to save data or free up a decoder.",
            "Pratinjau memakai SD tanpa suara. Pilih lebih sedikit kamera untuk menghemat data atau mengurangi beban dekoder."),14,MUTED),-1,-2,0);
        action(d,t("Cancel","Batal"),false,()->{});
        d.show();
    }

    private final class Dashboard extends ViewGroup {
        final ScrollView tools=new ScrollView(CameraWall.this);
        final ScrollView viewport=new ScrollView(CameraWall.this);
        final Board board=new Board();
        final LinearLayout pager=box(true);
        final String note;
        TextView activity,pauseAll,layout;
        boolean wide,compactActions,demoInHeader;
        int lastWidth,lastHeight,rail;
        int lastLive=-1;
        boolean lastPaused;

        Dashboard(String note) {
            super(CameraWall.this);
            setMotionEventSplittingEnabled(false);
            this.note=note;
            viewport.setVerticalScrollBarEnabled(false);
            viewport.setOnScrollChangeListener((v,x,y,ox,oy)->refresh());
            viewport.addView(board);
            addView(tools);
            addView(viewport);
            addView(pager);
            int pages=state.pages(cameras.length());
            if(pages>1) {
                TextView prev=iconButton(PREVIOUS,t("Previous page","Halaman sebelumnya"),v->changePage(-1));
                TextView next=iconButton(NEXT,t("Next page","Halaman berikutnya"),v->changePage(1));
                prev.setEnabled(state.page()>0);
                next.setEnabled(state.page()+1<pages);
                prev.setAlpha(prev.isEnabled()?1f:.35f);
                next.setAlpha(next.isEnabled()?1f:.35f);
                TextView count=text((state.page()+1)+" / "+pages,14,ON_MINT_CONT);
                count.setTypeface(strong);
                count.setGravity(Gravity.CENTER);
                count.setBackground(pillBg(MINT_CONT,22,0,0));
                count.setContentDescription(t("Page ","Halaman ")+(state.page()+1)+t(" of "," dari ")+pages);
                pager.setGravity(Gravity.CENTER);
                pager.addView(prev,new LinearLayout.LayoutParams(dp(48),dp(48)));
                add(pager,count,-2,dp(42),0);
                pager.addView(next,new LinearLayout.LayoutParams(dp(48),dp(48)));
            } else pager.setVisibility(GONE);
        }
        void header(int width) {
            tools.removeAllViews();
            LinearLayout main=box(false);
            boolean tight=!wide && lastHeight<dp(650);
            boolean roomy=!wide && lastHeight>=dp(740);
            main.setPadding(0,0,0,dp(tight?4:roomy?15:8));
            tools.addView(main);
            LinearLayout top=box(true);
            TextView brand=logo();
            if(wide) brand.setTextSize(18);
            top.addView(brand,new LinearLayout.LayoutParams(0,-2,1));
            float scale=getResources().getConfiguration().fontScale;
            demoInHeader=!wide && offlineDemo && width>=dp(300)*scale;
            if(demoInHeader) {
                TextView demo=text("DEMO",12,0xffffe0a0);
                demo.setTypeface(strong);
                demo.setBackground(pillBg(0xff4c3b15,20,0,0));
                add(top,demo,-2,-2,0);
            }
            top.addView(iconButton(SETTINGS,t("Settings","Setelan"),v->settings()),new LinearLayout.LayoutParams(dp(48),dp(48)));
            main.addView(top,new LinearLayout.LayoutParams(-1,-2));
            boolean stacked=wide || width<dp(288)*scale;
            compactActions=!stacked && width<dp(364)*scale;
            LinearLayout controls=box(!stacked);
            controls.setPadding(0,dp(tight?4:roomy?12:7),0,0);
            LinearLayout titles=box(false);
            TextView heading=text(t("Overview","Pantauan"),wide || compactActions?23:26,FG);
            heading.setPadding(0,0,0,0);
            heading.setTypeface(strong);
            heading.setAccessibilityHeading(true);
            titles.addView(heading,new LinearLayout.LayoutParams(-1,-2));
            activity=text("",13,MUTED);
            activity.setPadding(0,dp(2),0,dp(stacked?6:0));
            titles.addView(activity,new LinearLayout.LayoutParams(-1,-2));
            controls.addView(titles,new LinearLayout.LayoutParams(stacked?-1:0,-2,stacked?0:1));
            if(cameras.length()>0) {
                boolean vertical=wide || width<dp(228)*scale;
                LinearLayout actions=box(!vertical);
                layout=pillButton("",true,v->layoutMenu());
                layout.setMinWidth(0);
                layout.setCompoundDrawablesRelative(icon(GRID,ON_MINT_CONT,17),null,icon(DOWN,ON_MINT_CONT,16),null);
                layout.setCompoundDrawablePadding(dp(5));
                layout.setPadding(dp(11),dp(7),dp(10),dp(7));
                pauseAll=pillButton("",false,v->{
                    state.pauseAll=!state.pauseAll;
                    refresh();
                });
                pauseAll.setCompoundDrawablePadding(dp(6));
                pauseAll.setPadding(dp(13),dp(7),dp(13),dp(7));
                pauseAll.setBackground(pillBg(SURF_HIGH,24,0,0));
                actions.addView(layout,new LinearLayout.LayoutParams(vertical?-1:-2,-2));
                LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(vertical?-1:-2,-2);
                if(vertical) lp.topMargin=dp(7); else lp.setMarginStart(dp(8));
                if(compactActions) {
                    lp.width=dp(48);
                    pauseAll.setMinWidth(dp(48));
                    pauseAll.setPadding(dp(13),0,dp(13),0);
                    pauseAll.setCompoundDrawablePadding(0);
                }
                actions.addView(pauseAll,lp);
                controls.addView(actions,new LinearLayout.LayoutParams(stacked?-1:-2,-2));
            }
            main.addView(controls,new LinearLayout.LayoutParams(-1,-2));
            if(!note.isEmpty()) main.addView(text(note,14,WARN),new LinearLayout.LayoutParams(-1,-2));
            if(cameras.length()==0) {
                main.addView(text(t("Pair a camera in Tapo, then refresh the list in Settings.",
                    "Tambahkan kamera di Tapo lalu perbarui daftar di Setelan."),16,FG));
                add(main,pillButton(t("Settings","Setelan"),true,v->settings()),-1,-2,0);
            }
            lastLive=-1;
            status();
        }
        void status() {
            if(activity==null) return;
            int live=0;
            for(Tile tile:board.tiles) if(tile.ready) live++;
            if(lastLive==live && lastPaused==state.pauseAll) return;
            lastLive=live;
            lastPaused=state.pauseAll;
            String line=state.pauseAll?t("Paused","Dijeda"):live+" / "+board.tiles.length+t(" active"," aktif");
            if(offlineDemo && !demoInHeader) line="DEMO  ·  "+line;
            activity.setText(line);
            activity.setTextColor(state.pauseAll?WARN:live>0?MINT:MUTED);
            if(pauseAll==null) return;
            String label=state.pauseAll?t("Resume all","Lanjutkan semua"):t("Pause all","Jeda semua");
            pauseAll.setText(compactActions?"":label);
            pauseAll.setContentDescription(label);
            pauseAll.setTooltipText(label);
            pauseAll.setCompoundDrawablesRelative(icon(state.pauseAll?PLAY:PAUSE,FG,compactActions?22:17),null,null,null);
            int cols=WallState.columns(state.size,wide,
                Math.round((lastWidth-rail-(wide?dp(12):0))/getResources().getDisplayMetrics().density),
                getResources().getConfiguration().fontScale);
            layout.setText(cols+"×"+((state.size+cols-1)/cols));
            layout.setContentDescription(t("Cameras per page, ","Kamera per halaman, ")+state.size);
        }
        void refresh() {
            if(this!=dashboard) return;
            for(Tile tile:board.tiles) tile.sync();
            status();
        }
        @Override protected void onMeasure(int ws,int hs) {
            int w=MeasureSpec.getSize(ws),h=MeasureSpec.getSize(hs);
            if(w!=lastWidth || h!=lastHeight || activity==null) {
                lastWidth=w;
                lastHeight=h;
                wide=w>h && w>=dp(580);
                rail=wide?Math.min(w/3,dp(202)):0;
                header(w);
            }
            int bottom=pager.getVisibility()==VISIBLE?dp(56):0;
            pager.measure(exact(wide?rail:w),exact(bottom));
            int boardWidth=wide?w-rail-dp(12):w;
            tools.measure(exact(wide?rail:w),MeasureSpec.makeMeasureSpec(wide?Math.max(0,h-bottom):
                cameras.length()==0?h:Math.min(h/2,dp(240)),MeasureSpec.AT_MOST));
            int boardHeight=wide?h:h-tools.getMeasuredHeight()-bottom;
            if(board.available!=boardHeight || board.landscape!=wide) board.forceLayout();
            board.available=boardHeight;
            board.landscape=wide;
            viewport.measure(exact(boardWidth),exact(boardHeight));
            setMeasuredDimension(w,h);
        }
        @Override protected void onLayout(boolean changed,int l,int t,int r,int b) {
            int w=r-l,h=b-t;
            tools.layout(0,0,tools.getMeasuredWidth(),tools.getMeasuredHeight());
            int y=wide?0:tools.getMeasuredHeight(),x=w-viewport.getMeasuredWidth();
            viewport.layout(x,y,w,y+viewport.getMeasuredHeight());
            int pagerY=h-pager.getMeasuredHeight();
            // The root has already applied system bar / gesture insets.
            // Keep navigation at this safe edge even on a short last page.
            pager.layout(0,pagerY,pager.getMeasuredWidth(),pagerY+pager.getMeasuredHeight());
            if(changed) post(this::refresh);
        }
    }

    private static int exact(int value) {
        return View.MeasureSpec.makeMeasureSpec(Math.max(0,value),View.MeasureSpec.EXACTLY);
    }

    private final class Board extends ViewGroup {
        final Tile[] tiles;
        int available,cols,tileWidth,tileHeight,gap,rowGap,topInset;
        boolean landscape;
        Board() {
            super(CameraWall.this);
            // The first finger owns a pinch even when the second finger
            // lands just beyond the edge of this small preview.
            setMotionEventSplittingEnabled(false);
            tiles=new Tile[state.shown(cameras.length())];
            for(int index=0;index<tiles.length;index++) {
                tiles[index]=new Tile(index,state.first+index);
                addView(tiles[index]);
            }
        }
        void stop() { for(Tile tile:tiles) tile.stop(); }
        @Override protected void onMeasure(int ws,int hs) {
            int width=MeasureSpec.getSize(ws);
            gap=dp(landscape || width<dp(312)?8:10);
            cols=WallState.columns(tiles.length,landscape,Math.round(width/getResources().getDisplayMetrics().density),
                getResources().getConfiguration().fontScale);
            int rows=(tiles.length+cols-1)/cols;
            tileWidth=Math.max(1,(width-gap*(cols-1))/cols);
            int maxHeight=(available-gap*(rows-1))/Math.max(1,rows);
            int picture=tileWidth*9/16;
            int room=maxHeight-picture;
            int footer=dp(48);
            for(Tile tile:tiles) {
                tile.measureDetails(tileWidth,room);
                tile.footer.measure(exact(tileWidth),MeasureSpec.makeMeasureSpec(0,MeasureSpec.UNSPECIFIED));
                footer=Math.max(footer,tile.footer.getMeasuredHeight());
            }
            // Keep the complete 16:9 image. Use surplus height for legible
            // captions and even gutters, not a spacer below the page buttons.
            // Large type can scroll without reducing any touch target.
            int gutters=available-(picture+footer)*rows;
            rowGap=rows>1?Math.max(dp(4),Math.min(gap,gutters/(rows-1))):gap;
            int spare=Math.max(0,gutters-rowGap*Math.max(0,rows-1));
            topInset=0;
            if(rows>0 && spare>0) {
                int moreGap=rows>1?Math.min(dp(6),spare/(rows*3)):0;
                rowGap+=moreGap;
                spare-=moreGap*(rows-1);
                int extra=Math.min(Math.max(0,dp(landscape?64:80)-footer),spare/rows);
                footer+=extra;
                spare-=extra*rows;
                if(rows>=2) {
                    int space=Math.min(dp(14),spare/(rows+1));
                    rowGap+=space;
                    topInset=Math.min(dp(26),(spare-space*(rows-1))/2);
                }
            }
            tileHeight=picture+footer;
            for(Tile tile:tiles) {
                tile.picture.getLayoutParams().height=picture;
                tile.measure(exact(tileWidth),exact(tileHeight));
            }
            setMeasuredDimension(width,Math.max(0,topInset+tileHeight*rows+rowGap*(rows-1)));
        }
        @Override protected void onLayout(boolean changed,int l,int t,int r,int b) {
            for(int i=0;i<tiles.length;i++) {
                int x=(i%cols)*(tileWidth+gap),y=topInset+(i/cols)*(tileHeight+rowGap);
                tiles[i].layout(x,y,x+tileWidth,y+tileHeight);
            }
        }
    }
    private final class Tile extends LinearLayout implements TextureView.SurfaceTextureListener {
        final int slot,index;
        final JSONObject camera;
        final String id,name;
        final boolean offline;
        final FrameLayout picture=new FrameLayout(CameraWall.this);
        final TextureView texture=new TextureView(CameraWall.this);
        final LinearLayout footer=box(true);
        final TextView label,message,toggle,metadata;
        final String fullLabel,model;
        final VideoZoom zoom=new VideoZoom();
        final GradientDrawable indicator=new GradientDrawable();
        final LinearLayout title=box(false);
        final Rect visible=new Rect();
        PreviewStream stream;
        boolean ready,scheduled,failed;
        String lastStatus="";
        int failure,attempts,frameWidth=16,frameHeight=9,detailSize=12;
        final Runnable begin=this::start;

        Tile(int slot,int index) {
            super(CameraWall.this);
            setMotionEventSplittingEnabled(false);
            this.slot=slot;
            this.index=index;
            camera=cameras.optJSONObject(index);
            id=camera.optString("id");
            name=camera.optString("name");
            offline=!camera.isNull("online") && !camera.optBoolean("online");
            setOrientation(VERTICAL);
            setBackground(pillBg(SURF_MED,18,OUTLINE,1));
            setClipToOutline(true);
            picture.setBackgroundColor(0xff081210);
            picture.setFocusable(true);
            picture.setForeground(new RippleDrawable(ColorStateList.valueOf(0x3563dfb7),null,null));
            texture.setOpaque(false);
            texture.setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
            texture.setSurfaceTextureListener(this);
            picture.addView(texture,new FrameLayout.LayoutParams(-1,-1));
            message=text("",13,0xffe3ebe8);
            message.setBackgroundColor(0xff13201d);
            message.setGravity(Gravity.CENTER);
            picture.addView(message,new FrameLayout.LayoutParams(-1,-1));
            addView(picture,new LinearLayout.LayoutParams(-1,dp(92)));
            picture.setOnClickListener(v->open());
            picture.setOnLongClickListener(v->{ details(); return true; });
            picture.setOnTouchListener(new ZoomTouch(picture,zoom,()->ready,this::fit));

            label=text(name,14,FG);
            label.setTypeface(strong);
            label.setPadding(0,0,0,0);
            label.setIncludeFontPadding(false);
            label.setBreakStrategy(android.text.Layout.BREAK_STRATEGY_SIMPLE);
            title.addView(label,new LinearLayout.LayoutParams(-1,-2));
            model=camera.optString("model_name",camera.optString("model","Tapo"));
            fullLabel=modelLabel(camera);
            metadata=text(model,12,MUTED);
            metadata.setPadding(0,dp(3),0,0);
            metadata.setIncludeFontPadding(false);
            metadata.setBreakStrategy(android.text.Layout.BREAK_STRATEGY_SIMPLE);
            indicator.setShape(GradientDrawable.OVAL);
            indicator.setColor(offlineDemo?WARN:MINT);
            indicator.setBounds(0,0,dp(6),dp(6));
            metadata.setCompoundDrawablePadding(dp(5));
            title.addView(metadata,new LinearLayout.LayoutParams(-1,-2));
            title.setBackground(new RippleDrawable(ColorStateList.valueOf(0x3063dfb7),null,null));
            title.setContentDescription(t("Camera details, ","Detail kamera, ")+name+", "+modelLabel(camera));
            title.setMinimumHeight(dp(48));
            title.setGravity(Gravity.CENTER_VERTICAL);
            title.setFocusable(true);
            title.setOnClickListener(v->details());
            footer.addView(title,new LinearLayout.LayoutParams(0,-2,1));
            toggle=iconButton(PAUSE,"",v->toggle());
            toggle.setBackgroundColor(Color.TRANSPARENT);
            footer.addView(toggle,new LinearLayout.LayoutParams(dp(48),dp(48)));
            addView(footer,new LinearLayout.LayoutParams(-1,0,1));
            update();
        }

        // Keep a numeric suffix visible even when sibling cameras share
        // a long prefix. Two lines are available on a roomy portrait grid.
        void measureDetails(int tileWidth,int room) {
            int start=dp(tileWidth<dp(165)?8:10);
            int width=Math.max(1,tileWidth-start-dp(48));
            int size=width<dp(100)?11:12;
            if(size!=detailSize) { detailSize=size; metadata.setTextSize(size); }
            int pad=dp(room>=dp(60)?6:3);
            title.setPadding(start,pad,0,pad);
            boolean wrap=room>=label.getLineHeight()*2+metadata.getLineHeight()+dp(3)+pad*2;
            int lines=wrap?2:1;
            if(label.getMaxLines()!=lines) label.setMaxLines(lines);
            android.text.TextPaint paint=label.getPaint();
            CharSequence shown=name;
            if(paint.measureText(name)>width) {
                if(!wrap) shown=TextUtils.ellipsize(name,paint,width,TextUtils.TruncateAt.MIDDLE);
                else {
                    int end=paint.breakText(name,true,width,null);
                    int split=name.lastIndexOf(' ',end);
                    if(split<=0 || name.length()-split<=2) {
                        int previous=split<=0?-1:name.lastIndexOf(' ',split-1);
                        split=previous>0?previous:Math.max(1,end);
                    }
                    if(split<name.length() && Character.isLowSurrogate(name.charAt(split))) split--;
                    String rest=name.substring(split).trim();
                    shown=name.substring(0,split).trim()+"\n"+TextUtils.ellipsize(rest,paint,width,TextUtils.TruncateAt.MIDDLE);
                }
            }
            if(!TextUtils.equals(label.getText(),shown)) label.setText(shown);
            // At high font scales it is better to wrap the data than to
            // discard either the model or the decoder's actual resolution.
            String line=model;
            if(ready) {
                String height=frameHeight+"p";
                line=model+" · "+height;
                if(metadata.getPaint().measureText(line)+dp(11)>width) line=model+"\n"+height;
            }
            if(!TextUtils.equals(line,metadata.getText())) metadata.setText(line);
        }

        private void open() {
            channel=index;
            showVideo(offlineDemo);
        }
        private void details() {
            Dialog d=sheet(name);
            LinearLayout body=d.findViewById(android.R.id.list);
            add(body,text(fullLabel,16,FG),-1,-2,0);
            if(camera.optBoolean("shared")) add(body,text(t("Shared camera","Kamera dibagikan"),14,MUTED),-1,-2,0);
            if(ready) add(body,text((offlineDemo?"DEMO":"SD")+"  ·  "+frameWidth+" × "+frameHeight,14,MUTED),-1,-2,0);
            action(d,t("Open camera","Buka kamera"),true,this::open);
            if(!offline && !state.pauseAll) action(d,actionName(),false,this::toggle);
            action(d,t("Done","Selesai"),false,()->{});
            d.show();
        }
        private String actionName() {
            if(failed) return t("Retry","Coba lagi");
            if(state.paused.contains(id)) return t("Resume","Lanjutkan");
            return t("Pause","Jeda");
        }
        private void toggle() {
            if(!failed) state.toggle(id);
            attempts=0;
            failed=false;
            dashboard.refresh();
        }
        private boolean eligible() {
            return dashboard!=null && getParent()==dashboard.board &&
                state.admit(id,foreground,isShown() && picture.getLocalVisibleRect(visible),texture.isAvailable(),offline);
        }
        void sync() {
            if(!eligible()) {
                stop();
            } else if(stream==null && !failed && !scheduled) {
                schedule(offlineDemo?0:slot*140L);
            }
            update();
        }
        private void schedule(long delay) {
            scheduled=true;
            postDelayed(begin,delay);
        }
        private void start() {
            scheduled=false;
            if(!eligible() || stream!=null || failed) return;
            SurfaceTexture surface=texture.getSurfaceTexture();
            if(surface==null) return;
            try {
                stream=new PreviewStream(slot,surface,id,camera.optString("model"),getAssets(),
                    offlineDemo?index:-1,new PreviewStream.Listener(){
                        public void picture(int w,int h) { showing(w,h); }
                        public void failed(int reason) { interrupted(reason); }
                    });
            } catch(RuntimeException unavailable) {
                interrupted(PreviewStream.BUSY);
            }
        }
        private void showing(int w,int h) {
            if(!eligible()) { stop(); return; }
            ready=true;
            attempts=0;
            frameWidth=w;
            frameHeight=h;
            fit();
            setKeepScreenOn(true);
            update();
            dashboard.status();
        }
        private void fit() {
            int w=texture.getWidth(),h=texture.getHeight();
            if(w<1 || h<1) return;
            int[] size=PlaybackMath.fit(w,h,frameWidth,frameHeight);
            zoom.size(size[0],size[1],w,h);
            Matrix transform=new Matrix();
            transform.setScale(zoom.scale()*size[0]/w,zoom.scale()*size[1]/h,w/2f,h/2f);
            transform.postTranslate(zoom.x(),zoom.y());
            texture.setTransform(transform);
        }
        private void interrupted(int reason) {
            stop();
            if(!eligible()) return;
            failure=reason;
            if(reason==PreviewStream.INTERRUPTED && attempts<2) {
                schedule((++attempts==1?2000:6000)+slot*140L);
            } else failed=true;
            update();
            dashboard.status();
        }
        void stop() {
            removeCallbacks(begin);
            scheduled=false;
            if(stream!=null) { stream.cancel(); stream=null; }
            ready=false;
            setKeepScreenOn(false);
            zoom.reset();
            message.setVisibility(VISIBLE);
            lastStatus="";
        }
        private void update() {
            boolean paused=state.pauseAll || state.paused.contains(id);
            String status;
            if(offline) status=t("Offline","Offline");
            else if(paused) status=t("Paused","Dijeda");
            else if(failed) status=failure==PreviewStream.BUSY?t("Decoder busy\nTry fewer cameras","Dekoder sibuk\nKurangi jumlah kamera"):
                failure==PreviewStream.UNSUPPORTED?t("Unsupported video","Video tidak didukung"):t("Stream interrupted","Video terputus");
            else if(ready) status=(offlineDemo?"DEMO":"LIVE")+"  ·  "+frameHeight+"p";
            else status=attempts==0?t("Connecting…","Menghubungkan…"):t("Reconnecting…","Menyambung lagi…");
            String key=status+state.pauseAll;
            if(lastStatus.equals(key)) return;
            lastStatus=key;
            if(!ready) message.setText(status);
            message.setVisibility(ready?GONE:VISIBLE);
            metadata.setCompoundDrawablesRelative(ready?indicator:null,null,null,null);
            metadata.setText(ready?model+" · "+frameHeight+"p":model);
            title.setContentDescription(t("Camera details, ","Detail kamera, ")+name+", "+fullLabel+", "+status);
            picture.setContentDescription(t("Open camera, ","Buka kamera, ")+name+", "+status);
            toggle.setVisibility(offline?GONE:VISIBLE);
            toggle.setEnabled(!state.pauseAll);
            toggle.setAlpha(state.pauseAll?.4f:1f);
            toggle.setContentDescription((state.pauseAll?t("All paused","Semua dijeda"):actionName())+", "+name);
            toggle.setTooltipText(toggle.getContentDescription());
            toggle.setCompoundDrawablesRelative(icon(paused?PLAY:failed?RETRY:PAUSE,paused||failed?MINT:MUTED,22),null,null,null);
        }
        @Override public void onSurfaceTextureAvailable(SurfaceTexture s,int w,int h) { sync(); }
        @Override public void onSurfaceTextureSizeChanged(SurfaceTexture s,int w,int h) { fit(); }
        @Override public void onSurfaceTextureUpdated(SurfaceTexture s) {}
        @Override public boolean onSurfaceTextureDestroyed(SurfaceTexture s) {
            stop();
            if(dashboard!=null && getParent()==dashboard.board) dashboard.status();
            return true;
        }
    }
}
