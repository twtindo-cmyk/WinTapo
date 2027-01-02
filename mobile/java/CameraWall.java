package com.gantech.wintapo.mobile;

import android.app.Dialog;
import android.content.res.ColorStateList;
import android.graphics.Bitmap;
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
import android.view.MotionEvent;
import android.view.TextureView;
import android.view.View;
import android.view.ViewConfiguration;
import android.view.ViewGroup;
import android.widget.BaseAdapter;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ListView;
import android.widget.ScrollView;
import android.widget.TextView;
import io.wintapo.tv.MainActivity;
import io.wintapo.tv.PreviewStream;
import io.wintapo.tv.VideoZoom;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.Map;
import static com.gantech.wintapo.mobile.WallIcon.Shape.*;

// Only the phone owns a live catalogue. The TV remains an idle D-pad list.
abstract class CameraWall extends MainActivity {
    private final WallState state=new WallState();
    private Dashboard dashboard;
    private CameraOrder edit;
    private final Map<Integer,Bitmap> thumbnails=new HashMap<>();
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
                    .put("model",r[2]).put("model_name",r[2]).put("hardware_version",r[3]).put("online",true).put("scene",i));
            }
        } catch(JSONException impossible) { throw new IllegalStateException(impossible); }
        cameras=orderCameras(cameras);
    }
    @Override protected String catalogueScope(String login,JSONObject session) {
        return CameraOrder.scope(login,session.optString("wintapo_order_scope"),session.optString("term_id"));
    }
    private String orderKey() { return "camera-order.v1."+(offlineDemo?"demo":accountScope); }
    private ArrayList<String> identifiers(JSONArray rows) {
        ArrayList<String> keys=new ArrayList<>();
        for(int i=0;i<rows.length();i++)
            keys.add(CameraOrder.key(orderKey(),rows.optJSONObject(i).optString("id")));
        return keys;
    }
    @Override protected JSONArray orderCameras(JSONArray rows) {
        String saved=prefs.getString(orderKey(),"");
        if(saved.isEmpty() || rows.length()==0) return rows;
        CameraOrder.Restored result=new CameraOrder.Restored(saved,identifiers(rows));
        if(!saved.equals(result.saved)) prefs.edit().putString(orderKey(),result.saved).apply();
        JSONArray sorted=new JSONArray();
        for(int i:result.positions) sorted.put(rows.optJSONObject(i));
        return sorted;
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
        old.drag.stop();
        old.board.stop();
    }
    @Override protected void resetCatalogue() {
        state.reset();
        edit=null;
        thumbnails.clear();
    }
    @Override protected void onPause() {
        if(dashboard!=null) dashboard.drag.stop();
        thumbnails.clear();
        if(dashboard!=null && dashboard.list!=null)
            ((BaseAdapter)dashboard.list.getAdapter()).notifyDataSetChanged();
        if(dashboard!=null) dashboard.board.stop();
        super.onPause();
    }
    @Override protected void onResume() {
        super.onResume();
        if(dashboard!=null) dashboard.refresh();
    }
    private void changePage(int step) {
        if(edit!=null) rememberPictures();
        state.move(step,cameras.length());
        channel=state.first;
        catalogue("");
    }
    private void layoutMenu() {
        Dialog d=sheet(t("Cameras per page","Kamera per halaman"));
        if(cameras.length()>1) {
            TextView order=action(d,t("Arrange cameras","Atur urutan"),false,()->beginOrder(-1));
            order.setCompoundDrawablesRelative(icon(SWAP,MINT,22),null,null,null);
        }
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

    protected final boolean editingOrder() { return edit!=null; }
    protected void orderModeChanged() {}
    @Override protected void backToParent() {
        if(edit!=null) {
            if(edit.list) switchList();
            else finishOrder(false);
        } else super.backToParent();
    }
    @Override public void onBackPressed() {
        if(edit!=null) backToParent();
        else super.onBackPressed();
    }
    private void beginOrder(int position) {
        if(edit!=null || dashboard==null || cameras.length()<2) return;
        edit=new CameraOrder(cameras.length(),state.first);
        edit.selected=position;
        dashboard.restyle();
        orderModeChanged();
    }
    private void rememberPictures() {
        // A list is allowed small, in-memory thumbnails from already-visible
        // streams. Never open a decoder just to populate another page.
        for(Tile tile:dashboard.board.tiles) {
            if(!tile.ready || !tile.texture.isAvailable()) continue;
            if(!thumbnails.containsKey(tile.index) && thumbnails.size()>=24) break;
            try {
                Bitmap frame=tile.texture.getBitmap(144,81);
                if(frame!=null) thumbnails.put(tile.index,frame);
            } catch(IllegalStateException lostSurface) { /* use the camera glyph */ }
        }
    }
    private void switchList() {
        if(!edit.list) rememberPictures();
        else if(edit.selected>=0) channel=edit.selected;
        edit.list=!edit.list;
        catalogue("");
    }
    private void finishOrder(boolean save) {
        if(save) {
            JSONArray sorted=new JSONArray();
            for(int i=0;i<cameras.length();i++) sorted.put(cameras.optJSONObject(edit.at(i)));
            String key=orderKey();
            prefs.edit().putString(key,CameraOrder.save(prefs.getString(key,""),identifiers(sorted))).apply();
            cameras=sorted;
            channel=state.first;
        } else channel=edit.origin;
        edit=null;
        thumbnails.clear();
        // Reuse the live textures if the same cameras are still on this page.
        if(channel==state.first && dashboard.board.align()) {
            dashboard.restyle();
            orderModeChanged();
        } else catalogue("");
        if(save) android.widget.Toast.makeText(this,t("Order saved","Urutan tersimpan"),android.widget.Toast.LENGTH_SHORT).show();
    }
    private void pick(int position) {
        if(edit.selected>=0 && edit.selected!=position) exchange(edit.selected,position,false);
        else {
            edit.selected=edit.selected==position?-1:position;
            dashboard.orderStatus("");
        }
    }
    private void exchange(int a,int b,boolean undo) {
        if(!undo) edit.swap(a,b);
        String msg=undo?t("Swap undone","Urutan dikembalikan"):
            t("Swapped ","Posisi ")+(a+1)+" ↔ "+(b+1)+t(""," ditukar");
        if(edit.list) {
            channel=b;
            state.setSize(state.size,state.limit,channel,cameras.length());
        } else if(!dashboard.board.align()) {
            channel=state.first;
            catalogue("");
        }
        dashboard.orderStatus(msg);
    }
    private void undo() {
        int[] pair=edit.undo();
        exchange(pair[0],pair[1],true);
    }

    private final class Dashboard extends ViewGroup {
        final ScrollView tools=new ScrollView(CameraWall.this);
        final ScrollView viewport=new ScrollView(CameraWall.this);
        final Board board=new Board();
        final ListView list=edit!=null && edit.list?new ListView(CameraWall.this):null;
        final View content;
        final Drag drag=new Drag();
        final LinearLayout pager=box(true);
        final String note;
        TextView activity,pauseAll,layout,hint;
        String feedback="";
        boolean wide,compactActions,demoInHeader;
        int lastWidth,lastHeight,rail,rowHeight;
        int lastLive=-1;
        boolean lastPaused;

        Dashboard(String note) {
            super(CameraWall.this);
            setMotionEventSplittingEnabled(false);
            this.note=note;
            viewport.setVerticalScrollBarEnabled(false);
            viewport.setOnScrollChangeListener((v,x,y,ox,oy)->refresh());
            if(list==null) {
                viewport.addView(board);
                content=viewport;
            } else {
                list.setDivider(null);
                list.setDividerHeight(dp(6));
                list.setAdapter(new BaseAdapter(){
                    public int getCount() { return cameras.length(); }
                    public long getItemId(int i) { return edit.at(i); }
                    public Object getItem(int i) { return cameras.optJSONObject(edit.at(i)); }
                    public View getView(int i,View convert,ViewGroup parent) {
                        OrderRow row=convert instanceof OrderRow?(OrderRow)convert:new OrderRow();
                        row.bind(i);
                        return row;
                    }
                });
                list.setOnItemClickListener((p,v,i,id)->pick(i));
                list.setSelection(edit.selected<0?state.first:edit.selected);
                content=list;
            }
            addView(tools);
            addView(content);
            addView(pager);
            pagination();
        }
        void pagination() {
            pager.removeAllViews();
            int pages=state.pages(cameras.length());
            boolean changed=edit!=null && edit.canUndo();
            pager.setVisibility(pages>1 || changed || list!=null?VISIBLE:GONE);
            pager.setGravity(Gravity.CENTER);
            if(list!=null) {
                TextView count=text(cameras.length()+t(" cameras"," kamera"),14,MUTED);
                pager.addView(count,new LinearLayout.LayoutParams(changed?0:-2,-2,changed?1:0));
            } else if(pages>1) {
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
                pager.addView(prev,new LinearLayout.LayoutParams(dp(48),dp(48)));
                if(changed && (wide || lastWidth<dp(320)*getResources().getConfiguration().fontScale)) {
                    count.setMaxLines(1);
                    count.setPadding(dp(3),0,dp(3),0);
                    int span=Math.max(dp(36),(wide?rail:lastWidth)-dp(144));
                    int room=span-dp(6);
                    if(pages>99) count.setText((state.page()+1)+"/"+pages);
                    float measured=count.getPaint().measureText(count.getText().toString());
                    if(measured>room) {
                        float fitted=count.getTextSize()*room/measured;
                        if(fitted<dp(10)) count.setText(Integer.toString(state.page()+1));
                        count.setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX,Math.max(dp(10),fitted));
                    }
                    pager.addView(count,new LinearLayout.LayoutParams(span,dp(40)));
                } else add(pager,count,-2,dp(42),0);
                pager.addView(next,new LinearLayout.LayoutParams(dp(48),dp(48)));
            }
            if(changed) {
                String undo=t("Undo","Urungkan");
                boolean small=wide || lastWidth<dp(320)*getResources().getConfiguration().fontScale;
                TextView button=small?iconButton(UNDO,undo,v->undo()):pillButton(undo,false,v->undo());
                if(!small) {
                    button.setCompoundDrawablesRelative(icon(UNDO,MINT,18),null,null,null);
                    button.setCompoundDrawablePadding(dp(5));
                    button.setPadding(dp(12),0,dp(12),0);
                    button.setTextSize(14);
                    button.setTextColor(MINT);
                    button.setBackgroundColor(Color.TRANSPARENT);
                    if(pages>1 && list==null) pager.addView(new View(CameraWall.this),new LinearLayout.LayoutParams(0,1,1));
                }
                button.setContentDescription(undo);
                pager.addView(button,new LinearLayout.LayoutParams(small?dp(48):-2,dp(48)));
            }
        }
        void restyle() {
            feedback="";
            tools.scrollTo(0,0);
            for(Tile tile:board.tiles) tile.mode();
            header(lastWidth);
            pagination();
            requestLayout();
        }
        void orderStatus(String message) {
            feedback=message;
            editText();
            for(Tile tile:board.tiles) tile.markSelection(false);
            if(list!=null) ((BaseAdapter)list.getAdapter()).notifyDataSetChanged();
            pagination();
        }
        void editText() {
            // An exchange across pages replaces the dashboard. Its header is
            // first constructed during measurement, after the input callback.
            if(activity==null || edit==null) return;
            String selected=edit.selected<0?"":cameras.optJSONObject(edit.at(edit.selected)).optString("name");
            String line=edit.selected>=0?t(selected+" selected",selected+" dipilih"):
                feedback.isEmpty()?t("Choose a camera","Pilih kamera"):feedback;
            activity.setText(line);
            hint.setText(edit.selected>=0?t("Tap a destination or drag","Ketuk tujuan atau seret"):
                t("Drag or tap two cameras","Seret atau ketuk dua kamera"));
        }
        TextView editButton(String name,boolean save) {
            TextView b=pillButton(name,save,v->finishOrder(save));
            b.setMinWidth(dp(60));
            b.setTextSize(14);
            b.setPadding(dp(11),dp(6),dp(11),dp(6));
            b.setBackground(pillBg(save?MINT:Color.TRANSPARENT,24,0,0));
            b.setTextColor(save?BG:MINT);
            return b;
        }
        void editHeader(LinearLayout main,int width) {
            float scale=getResources().getConfiguration().fontScale;
            boolean stacked=wide || width<dp(280)*scale;
            TextView heading=text(t("Arrange cameras","Atur urutan"),17,FG);
            heading.setAccessibilityHeading(true);
            heading.setTypeface(strong);
            heading.setGravity(Gravity.CENTER);
            heading.setPadding(0,dp(3),0,dp(3));
            LinearLayout top=box(true);
            if(stacked) main.addView(heading,new LinearLayout.LayoutParams(-1,-2));
            top.addView(editButton(t("Cancel","Batal"),false),new LinearLayout.LayoutParams(stacked?0:-2,-2,stacked?1:0));
            if(!stacked) top.addView(heading,new LinearLayout.LayoutParams(0,-2,1));
            top.addView(editButton(t("Save","Simpan"),true),new LinearLayout.LayoutParams(stacked?0:-2,-2,stacked?1:0));
            main.addView(top,new LinearLayout.LayoutParams(-1,-2));
            LinearLayout controls=box(!wide);
            controls.setPadding(0,dp(wide?10:6),0,0);
            LinearLayout labels=box(false);
            activity=text("",15,FG);
            activity.setTypeface(strong);
            activity.setSingleLine();
            activity.setEllipsize(TextUtils.TruncateAt.MIDDLE);
            activity.setAccessibilityLiveRegion(ACCESSIBILITY_LIVE_REGION_POLITE);
            activity.setPadding(dp(3),0,dp(4),0);
            hint=text("",13,MUTED);
            hint.setPadding(dp(3),dp(2),dp(4),dp(wide?7:0));
            labels.addView(activity,new LinearLayout.LayoutParams(-1,-2));
            labels.addView(hint,new LinearLayout.LayoutParams(-1,-2));
            controls.addView(labels,new LinearLayout.LayoutParams(wide?-1:0,-2,wide?0:1));
            String label=list==null?t("List","Daftar"):"Grid";
            WallIcon.Shape symbol=list==null?LIST:GRID;
            boolean mini=!wide && width<dp(272)*scale;
            TextView mode=mini?iconButton(symbol,label,v->switchList()):pillButton(label,false,v->switchList());
            if(!mini) {
                mode.setCompoundDrawablesRelative(icon(symbol,FG,18),null,null,null);
                mode.setCompoundDrawablePadding(dp(6));
                mode.setPadding(dp(12),dp(6),dp(12),dp(6));
                mode.setTextSize(14);
                mode.setBackground(pillBg(SURF_HIGH,24,0,0));
            }
            mode.setContentDescription(label);
            controls.addView(mode,new LinearLayout.LayoutParams(wide?-1:-2,-2));
            main.addView(controls,new LinearLayout.LayoutParams(-1,-2));
            editText();
        }
        void header(int width) {
            tools.removeAllViews();
            LinearLayout main=box(false);
            boolean tight=!wide && lastHeight<dp(650);
            boolean roomy=!wide && lastHeight>=dp(740);
            main.setPadding(0,0,0,dp(tight?4:roomy?15:8));
            tools.addView(main);
            if(edit!=null) { editHeader(main,width); return; }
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
            if(activity==null || edit!=null) return;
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
                if(edit!=null) pagination();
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
            if(list!=null) {
                int n=Math.max(1,cameras.length());
                int row=Math.max(dp(58),Math.min(dp(80),(boardHeight-(n-1)*list.getDividerHeight())/n));
                if(row!=rowHeight) {
                    rowHeight=row;
                    list.invalidateViews();
                }
            }
            content.measure(exact(boardWidth),exact(boardHeight));
            setMeasuredDimension(w,h);
        }
        @Override protected void onLayout(boolean changed,int l,int t,int r,int b) {
            int w=r-l,h=b-t;
            tools.layout(0,0,tools.getMeasuredWidth(),tools.getMeasuredHeight());
            int y=wide?0:tools.getMeasuredHeight(),x=w-content.getMeasuredWidth();
            content.layout(x,y,w,y+content.getMeasuredHeight());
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

    private TextView orderNumber() {
        TextView n=text("",13,MUTED);
        n.setTypeface(strong);
        n.setGravity(Gravity.CENTER);
        n.setMinWidth(dp(24));
        n.setMinHeight(dp(24));
        n.setPadding(dp(4),0,dp(4),0);
        return n;
    }
    private void selection(View card,int position,String name,TextView number,ImageView grip,boolean target) {
        boolean picked=position==edit.selected;
        card.setSelected(picked);
        card.setBackground(pillBg(picked || target?MINT_CONT:SURF_MED,18,picked || target?MINT:OUTLINE,picked || target?3:1));
        number.setBackground(pillBg(picked?MINT:SURF_HIGH,20,0,0));
        number.setTextColor(picked?BG:MUTED);
        number.setText(Integer.toString(position+1));
        grip.setImageDrawable(icon(picked?CHECK:target?SWAP:GRIP,picked || target?MINT:MUTED,19));
        String action=picked?t("Selected","Dipilih"):edit.selected<0?t("Choose","Pilih"):t("Swap with","Tukar dengan");
        card.setContentDescription(action+", "+name+", "+t("position ","posisi ")+(position+1));
    }

    // List mode works across pages without another group of live streams.
    private final class OrderRow extends LinearLayout {
        final TextView number=orderNumber(),name=text("",15,FG),info=text("",13,MUTED);
        final ImageView photo=new ImageView(CameraWall.this),grip=new ImageView(CameraWall.this);
        int position;
        OrderRow() {
            super(CameraWall.this);
            setOrientation(HORIZONTAL);
            setGravity(Gravity.CENTER_VERTICAL);
            setPaddingRelative(dp(10),dp(4),0,dp(4));
            addView(number,new LinearLayout.LayoutParams(-2,-2));
            LinearLayout.LayoutParams frame=new LinearLayout.LayoutParams(dp(60),dp(34));
            frame.setMarginStart(dp(8));
            photo.setBackground(pillBg(SURF_HIGH,7,0,0));
            photo.setClipToOutline(true);
            addView(photo,frame);
            LinearLayout labels=box(false);
            name.setTypeface(strong);
            name.setPaddingRelative(dp(10),0,0,0);
            info.setPaddingRelative(dp(10),dp(2),0,0);
            labels.addView(name,new LinearLayout.LayoutParams(-1,-2));
            labels.addView(info,new LinearLayout.LayoutParams(-1,-2));
            addView(labels,new LinearLayout.LayoutParams(0,-2,1));
            grip.setScaleType(ImageView.ScaleType.CENTER);
            grip.setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
            grip.setOnTouchListener((v,e)->dashboard.drag.handle(this,position,e));
            addView(grip,new LinearLayout.LayoutParams(dp(48),dp(48)));
        }
        void bind(int i) {
            position=i;
            setMinimumHeight(dashboard.rowHeight);
            int width=dashboard.rowHeight>dp(66) && dashboard.lastWidth>=dp(340)?dp(76):dp(60);
            photo.getLayoutParams().width=width;
            photo.getLayoutParams().height=width*9/16;
            int index=edit.at(i);
            JSONObject camera=cameras.optJSONObject(index);
            String label=camera.optString("name");
            name.setText(label);
            info.setText(t("Page ","Hlm. ")+(i/state.size+1)+" · "+camera.optString("model_name",camera.optString("model","Tapo")));
            Bitmap sample=thumbnails.get(index);
            if(sample!=null) {
                photo.setScaleType(ImageView.ScaleType.CENTER_CROP);
                photo.setImageBitmap(sample);
            } else {
                photo.setScaleType(ImageView.ScaleType.CENTER);
                photo.setImageDrawable(icon(PHOTO,MUTED,19));
            }
            selection(this,i,label,number,grip,false);
            setContentDescription(getContentDescription()+", "+info.getText());
        }
    }

    // Hit-test the original slots, never the translated view. This also keeps
    // the native texture and its decoding ticket together during a drag.
    private final class Drag {
        private final int slop=ViewConfiguration.get(CameraWall.this).getScaledTouchSlop();
        private final int[] location=new int[2];
        private View moving,over;
        private int from;
        private float x,y;
        private boolean held,dragging;
        void start(View v,int position,float startX,float startY,boolean hold) {
            stop();
            moving=v; from=position; x=startX; y=startY; held=hold;
            v.getParent().requestDisallowInterceptTouchEvent(true);
        }
        void stop() {
            if(moving==null) return;
            moving.setTranslationX(0); moving.setTranslationY(0);
            moving.setTranslationZ(0); moving.setAlpha(1);
            if(moving.getParent()!=null) moving.getParent().requestDisallowInterceptTouchEvent(false);
            if(edit!=null && over!=null) highlight(over,false);
            moving=over=null; dragging=held=false;
        }
        void highlight(View v,boolean target) {
            if(v instanceof Tile) ((Tile)v).markSelection(target);
            else {
                OrderRow row=(OrderRow)v;
                selection(row,row.position,row.name.getText().toString(),row.number,row.grip,target);
            }
        }
        View hit(float rawX,float rawY) {
            ViewGroup parent=(ViewGroup)moving.getParent();
            if(parent==null) return null;
            dashboard.content.getLocationOnScreen(location);
            if(rawX<location[0] || rawX>=location[0]+dashboard.content.getWidth() ||
               rawY<location[1] || rawY>=location[1]+dashboard.content.getHeight()) return null;
            for(int i=0;i<parent.getChildCount();i++) {
                View child=parent.getChildAt(i);
                if(child==moving) continue;
                child.getLocationOnScreen(location);
                if(rawX>=location[0] && rawX<location[0]+child.getWidth() &&
                   rawY>=location[1] && rawY<location[1]+child.getHeight()) return child;
            }
            return null;
        }
        boolean handle(View v,int position,MotionEvent e) {
            int action=e.getActionMasked();
            if(action==MotionEvent.ACTION_DOWN) {
                start(v,position,e.getRawX(),e.getRawY(),false);
                return true;
            }
            if(moving!=v) return true;
            if(action==MotionEvent.ACTION_CANCEL || e.getPointerCount()!=1) {
                stop(); dashboard.editText(); return true;
            }
            float dx=e.getRawX()-x,dy=e.getRawY()-y;
            if(!dragging && Math.hypot(dx,dy)>slop) {
                dragging=true;
                edit.selected=from;
                dashboard.editText();
                for(Tile tile:dashboard.board.tiles) tile.markSelection(false);
                if(dashboard.list!=null)
                    for(int i=0;i<dashboard.list.getChildCount();i++) highlight(dashboard.list.getChildAt(i),false);
                v.setTranslationZ(dp(8)); v.setAlpha(.82f);
            }
            if(dragging) {
                v.setTranslationX(v instanceof OrderRow?0:dx);
                v.setTranslationY(dy);
                View dest=hit(e.getRawX(),e.getRawY());
                if(dest!=over) {
                    if(over!=null) highlight(over,false);
                    over=dest;
                    if(over!=null) {
                        highlight(over,true);
                        int pos=over instanceof Tile?((Tile)over).position:((OrderRow)over).position;
                        dashboard.activity.setText(cameras.optJSONObject(edit.at(from)).optString("name")+" ↔ "+
                            cameras.optJSONObject(edit.at(pos)).optString("name"));
                    } else dashboard.editText();
                    dashboard.hint.setText(over==null?t("Drag onto a camera","Seret ke kamera tujuan"):
                        t("Release to swap","Lepas untuk menukar"));
                }
            }
            if(action==MotionEvent.ACTION_UP) {
                boolean click=!held && !dragging;
                int dest=over instanceof Tile?((Tile)over).position:over instanceof OrderRow?((OrderRow)over).position:-1;
                stop();
                if(dest>=0) exchange(from,dest,false);
                else if(click) {
                    if(v instanceof Tile) v.performClick();
                    else pick(position);
                } else dashboard.editText();
            }
            return true;
        }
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
            setClipChildren(false);
            tiles=new Tile[edit!=null && edit.list?0:state.shown(cameras.length())];
            for(int index=0;index<tiles.length;index++) {
                tiles[index]=new Tile(index,state.first+index);
                addView(tiles[index]);
            }
        }
        boolean align() {
            if(tiles.length==0) return false;
            Tile[] aligned=new Tile[tiles.length];
            for(int i=0;i<tiles.length;i++) {
                int pos=state.first+i;
                JSONObject camera=cameras.optJSONObject(edit==null?pos:edit.at(pos));
                for(Tile tile:tiles) if(tile.camera==camera) aligned[i]=tile;
                if(aligned[i]==null) return false;
            }
            for(int i=0;i<tiles.length;i++) {
                tiles[i]=aligned[i];
                tiles[i].position=state.first+i;
                if(edit==null) tiles[i].index=tiles[i].position;
            }
            requestLayout();
            return true;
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
                if(edit==null) tile.measureDetails(tileWidth,room);
                View caption=edit==null?tile.footer:tile.arrange;
                caption.measure(exact(tileWidth),MeasureSpec.makeMeasureSpec(0,MeasureSpec.UNSPECIFIED));
                footer=Math.max(footer,caption.getMeasuredHeight());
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
        final int slot;
        int index,position;
        float downX,downY;
        final JSONObject camera;
        final String id,name;
        final boolean offline;
        final FrameLayout picture=new FrameLayout(CameraWall.this);
        final TextureView texture=new TextureView(CameraWall.this);
        final LinearLayout footer=box(true);
        final LinearLayout arrange=box(true);
        final TextView number=orderNumber();
        final ImageView grip=new ImageView(CameraWall.this);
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

        Tile(int slot,int position) {
            super(CameraWall.this);
            setMotionEventSplittingEnabled(false);
            this.slot=slot;
            this.position=position;
            index=edit==null?position:edit.at(position);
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
            picture.setOnLongClickListener(v->{
                if(zoom.active() || edit!=null || cameras.length()<2 || dashboard==null) return false;
                beginOrder(this.position);
                // Cancel the old picture press. Its parent tile retains the
                // pointer, so the same finger can drag without lifting first.
                long now=android.os.SystemClock.uptimeMillis();
                MotionEvent cancel=MotionEvent.obtain(now,now,MotionEvent.ACTION_CANCEL,0,0,0);
                super.dispatchTouchEvent(cancel);
                cancel.recycle();
                dashboard.drag.start(this,this.position,downX,downY,true);
                return true;
            });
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
            arrange.setPaddingRelative(dp(6),0,dp(5),0);
            arrange.setMinimumHeight(dp(48));
            arrange.addView(number,new LinearLayout.LayoutParams(-2,-2));
            TextView cameraName=text(name,14,FG);
            cameraName.setTypeface(strong);
            cameraName.setPaddingRelative(dp(6),dp(4),dp(2),dp(4));
            cameraName.setSingleLine();
            cameraName.setEllipsize(TextUtils.TruncateAt.MIDDLE);
            arrange.addView(cameraName,new LinearLayout.LayoutParams(0,-2,1));
            arrange.addView(grip,new LinearLayout.LayoutParams(dp(19),dp(24)));
            addView(arrange,new LinearLayout.LayoutParams(-1,0,1));
            setOnClickListener(v->{if(edit!=null) pick(this.position);});
            setOnFocusChangeListener((v,focused)->{if(edit!=null) markSelection(false);});
            mode();
            update();
        }
        void mode() {
            boolean editing=edit!=null;
            setClickable(editing);
            setFocusable(editing);
            setImportantForAccessibility(editing?IMPORTANT_FOR_ACCESSIBILITY_YES:IMPORTANT_FOR_ACCESSIBILITY_NO);
            picture.setImportantForAccessibility(editing?IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS:IMPORTANT_FOR_ACCESSIBILITY_YES);
            picture.setFocusable(!editing);
            arrange.setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS);
            footer.setVisibility(editing?GONE:VISIBLE);
            arrange.setVisibility(editing?VISIBLE:GONE);
            if(editing) markSelection(false);
            else {
                setSelected(false);
                setForeground(null);
                setContentDescription(null);
                setBackground(pillBg(SURF_MED,18,OUTLINE,1));
            }
        }
        void markSelection(boolean target) {
            selection(this,position,name,number,grip,target);
            if(target || position==edit.selected || (isFocused() && !isInTouchMode()))
                setForeground(pillBg(Color.TRANSPARENT,18,MINT,3));
            else setForeground(null);
        }
        @Override public boolean dispatchTouchEvent(MotionEvent e) {
            if(edit==null) {
                if(e.getActionMasked()==MotionEvent.ACTION_DOWN) { downX=e.getRawX(); downY=e.getRawY(); }
                return super.dispatchTouchEvent(e);
            }
            if(dashboard==null) return false;
            // Leave vertical scrolling available on a tall grid. Its drag
            // handles, and a hold made from Overview, always own the gesture.
            boolean accepted=dashboard.drag.handle(this,position,e);
            if(e.getActionMasked()==MotionEvent.ACTION_DOWN && e.getX()<getWidth()-dp(44) &&
                (dashboard.viewport.canScrollVertically(1) || dashboard.viewport.canScrollVertically(-1)))
                getParent().requestDisallowInterceptTouchEvent(false);
            return accepted;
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
                    offlineDemo?camera.optInt("scene",index):-1,new PreviewStream.Listener(){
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
