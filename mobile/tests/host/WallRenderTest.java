package com.gantech.wintapo.mobile;

import android.app.*;
import android.content.res.*;
import android.graphics.*;
import android.os.*;
import android.widget.*;
import android.view.*;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.*;
import org.robolectric.android.controller.ActivityController;
import org.robolectric.annotation.*;
import org.robolectric.shadows.ShadowDialog;
import java.io.*;
import org.robolectric.shadows.ShadowMediaCodec;
import org.jcodec.codecs.h264.H264Decoder;
import org.jcodec.common.model.Picture;
import org.jcodec.common.model.ColorSpace;
import org.jcodec.scale.Yuv420jToRgb;
import java.nio.ByteBuffer;
import java.util.*;
import java.util.concurrent.*;
import org.robolectric.shadows.ShadowSurfaceView;
import static org.junit.Assert.*;
import static org.robolectric.Shadows.shadowOf;

@RunWith(RobolectricTestRunner.class)
@Config(sdk={28,29,30,35,36},shadows={WallRenderTest.HostSurface.class,WallRenderTest.HostTexture.class,WallRenderTest.HostPlayer.class},manifest=Config.NONE,qualifiers="w412dp-h880dp-port-night-mdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
public class WallRenderTest {
    // The host has no SurfaceFlinger. Model TextureView ownership, while the
    // actual bridge still handles reservation, cancellation and H.264 frames.
    @Implements(Surface.class)
    public static class HostSurface extends org.robolectric.shadows.ShadowNativeSurface {
        private boolean attached;
        @Implementation protected void __constructor__(SurfaceTexture texture) {
            attached=texture!=null;
        }
        @Implementation protected boolean isValid() { return attached; }
        @Implementation protected void release() { attached=false; }
    }
    // TextureView has no hardware readback on this host. Return the decoded
    // sample drawn behind it, or null for an unpopulated surface.
    @Implements(TextureView.class)
    public static class HostTexture extends org.robolectric.shadows.ShadowTextureView {
        @RealObject TextureView texture;
        @Implementation protected Bitmap getBitmap(int width,int height) {
            android.graphics.drawable.Drawable bg=((View)texture.getParent()).getBackground();
            if(!(bg instanceof android.graphics.drawable.BitmapDrawable)) return null;
            Bitmap sample=((android.graphics.drawable.BitmapDrawable)bg).getBitmap();
            return Bitmap.createScaledBitmap(sample,width,height,true);
        }
    }
    @Implements(SurfaceView.class)
    public static class HostPlayer extends ShadowSurfaceView {
        private final FakeSurfaceHolder holder=new FakeSurfaceHolder() {
            final Surface surface=new Surface(new SurfaceTexture(false));
            @Override public Surface getSurface() { return surface; }
        };
        @Implementation protected SurfaceHolder getHolder() { return holder; }
    }
    static File folder=new File(System.getProperty("wintapo.out"));
    static int exact(int px){return View.MeasureSpec.makeMeasureSpec(px,View.MeasureSpec.EXACTLY);}
    static void draw(View root,int w,int h,String name) throws Exception {
        root.measure(exact(w),exact(h));
        root.layout(0,0,w,h);
        Bitmap b=Bitmap.createBitmap(w,h,Bitmap.Config.ARGB_8888);
        root.draw(new Canvas(b));
        try(FileOutputStream out=new FileOutputStream(new File(folder,name+".png"))) {b.compress(Bitmap.CompressFormat.PNG,100,out);}
        b.recycle();
        System.out.println("Drawn "+name);
    }
    static TextView search(View v,String text) {
        if(v instanceof TextView && text.equals(((TextView)v).getText().toString())) return (TextView)v;
        if(v instanceof ViewGroup) {
            ViewGroup g=(ViewGroup)v;
            for(int i=0;i<g.getChildCount();i++) {
                TextView found=search(g.getChildAt(i),text);
                if(found!=null) return found;
            }
        }
        return null;
    }
    final ConcurrentMap<Integer,Bitmap> samples=new ConcurrentHashMap<>();
    final Map<Integer,Integer> keys=new HashMap<>();
    final Set<Integer> focusScenes=ConcurrentHashMap.newKeySet();
    volatile boolean inFocus;
    final Set<Thread> workers=ConcurrentHashMap.newKeySet();
    void codec(AssetManager m) throws Exception {
        try(DataInputStream in=new DataInputStream(m.open("sd.h264pack"))) {
            for(int i=0;i<180;i++){
                byte[] frame=new byte[Integer.reverseBytes(in.readInt())];
                in.readFully(frame);
                if(i%30==0) keys.put(Arrays.hashCode(frame),i/30);
            }
        }
        assertEquals(6,keys.size());
        ShadowMediaCodec.addDecoder("video/avc",new ShadowMediaCodec.CodecConfig(256*1024,1024,(in,out)->{
            byte[] access=new byte[in.remaining()]; in.get(access);
            workers.add(Thread.currentThread());
            Integer scene=keys.get(Arrays.hashCode(access));
            if(scene!=null && inFocus) focusScenes.add(scene);
            if(scene!=null && !samples.containsKey(scene)) {
                Picture pic=new H264Decoder().decodeFrame(ByteBuffer.wrap(access),Picture.create(640,368,ColorSpace.YUV420).getData());
                Picture rgb=Picture.create(pic.getWidth(),pic.getHeight(),ColorSpace.RGB);
                new Yuv420jToRgb().transform(pic,rgb);
                byte[] values=rgb.getPlaneData(0);
                int[] pixels=new int[640*360];
                for(int i=0;i<pixels.length;i++) pixels[i]=Color.rgb(values[3*i]+128,values[3*i+1]+128,values[3*i+2]+128);
                samples.put(scene,Bitmap.createBitmap(pixels,640,360,Bitmap.Config.ARGB_8888));
            }
            out.put((byte)1);
            try { Thread.sleep(38); } catch(InterruptedException e) { Thread.currentThread().interrupt(); }
        }));
    }
    static void collect(View v,List<TextureView> views){
        if(v instanceof TextureView) views.add((TextureView)v);
        if(v instanceof ViewGroup) for(int i=0;i<((ViewGroup)v).getChildCount();i++) collect(((ViewGroup)v).getChildAt(i),views);
    }
    static List<TextureView> textures(View root){
        List<TextureView> views=new ArrayList<>();
        collect(root,views);
        return views;
    }
    static void connect(List<TextureView> views) {
        for(TextureView v:views) {
            if(!v.isAvailable()) v.setSurfaceTexture(new SurfaceTexture(false));
            v.getSurfaceTextureListener().onSurfaceTextureAvailable(v.getSurfaceTexture(),v.getWidth(),v.getHeight());
            assertTrue(v.isAvailable() && v.isShown() && v.getLocalVisibleRect(new Rect()));
        }
    }
    static TextView awaitText(View root,String label) throws Exception {
        for(int i=0;i<160;i++) {
            shadowOf(Looper.getMainLooper()).idleFor(java.time.Duration.ofMillis(10));
            TextView found=search(root,label);
            if(found!=null && found.isShown()) return found;
            Thread.sleep(35);
        }
        throw new AssertionError("No visible text "+label);
    }
    static View description(View v,String prefix) {
        if(v.getContentDescription()!=null && v.getContentDescription().toString().startsWith(prefix)) return v;
        if(v instanceof ViewGroup) {
            ViewGroup g=(ViewGroup)v;
            for(int i=0;i<g.getChildCount();i++) {
                View found=description(g.getChildAt(i),prefix);
                if(found!=null) return found;
            }
        }
        return null;
    }
    static void click(View v) {
        assertNotNull(v);
        assertTrue(v.isShown() && v.isEnabled());
        assertTrue(v.performClick());
        shadowOf(Looper.getMainLooper()).idle();
    }
    // Drive the real OnTouchListener with Android multi-pointer events. A
    // pinch must not leak a click/long press into the tile or the player.
    private static void send(View target,long start,int step,int action,float... xs) {
        sendAt(target,start,step,action,target.getHeight()/2f,xs);
    }
    private static void sendAt(View target,long start,int step,int action,float y,float... xs) {
        MotionEvent.PointerProperties[] props=new MotionEvent.PointerProperties[xs.length];
        MotionEvent.PointerCoords[] coords=new MotionEvent.PointerCoords[xs.length];
        for(int n=0;n<xs.length;n++) {
            props[n]=new MotionEvent.PointerProperties();
            props[n].id=n;
            props[n].toolType=MotionEvent.TOOL_TYPE_FINGER;
            coords[n]=new MotionEvent.PointerCoords();
            coords[n].x=xs[n];
            coords[n].y=y;
            coords[n].pressure=1f;
            coords[n].size=.15f;
        }
        MotionEvent ev=MotionEvent.obtain(start,start+step*22L,action,xs.length,props,coords,
            0,0,1,1,0,0,InputDevice.SOURCE_TOUCHSCREEN,0);
        try { assertTrue("Gesture not accepted, action "+action,target.dispatchTouchEvent(ev)); }
        finally { ev.recycle(); }
    }
    private static void pinch(View target,boolean enlarge) {
        long start=SystemClock.uptimeMillis();
        float x=target.getWidth()/2f;
        float a=enlarge?x*.20f:x*.92f;
        float b=enlarge?x*.92f:x*.12f;
        send(target,start,0,MotionEvent.ACTION_DOWN,x-a);
        send(target,start,1,MotionEvent.ACTION_POINTER_DOWN|(1<<MotionEvent.ACTION_POINTER_INDEX_SHIFT),x-a,x+a);
        for(int s=1;s<=10;s++) {
            float radius=a+(b-a)*s/10f;
            send(target,start,1+s,MotionEvent.ACTION_MOVE,x-radius,x+radius);
        }
        send(target,start,12,MotionEvent.ACTION_POINTER_UP|(1<<MotionEvent.ACTION_POINTER_INDEX_SHIFT),x-b,x+b);
        send(target,start,13,MotionEvent.ACTION_UP,x-b);
        shadowOf(Looper.getMainLooper()).idle();
    }
    private static void pan(View target) {
        long start=SystemClock.uptimeMillis();
        float x=target.getWidth()*.5f;
        send(target,start,0,MotionEvent.ACTION_DOWN,x);
        send(target,start,1,MotionEvent.ACTION_MOVE,x+38);
        send(target,start,2,MotionEvent.ACTION_UP,x+38);
        shadowOf(Looper.getMainLooper()).idle();
    }
    private static void pinchAcrossTiles(TextureView texture,TextureView neighbour) {
        View tile=(View)texture.getParent().getParent();
        View board=(View)tile.getParent();
        // Dispatch on the board so pointer splitting, child hit testing
        // and translation to the first thumbnail's coordinates all run.
        long start=SystemClock.uptimeMillis();
        float w=tile.getWidth();
        float y=tile.getTop()+texture.getHeight()/2f;
        int second=1<<MotionEvent.ACTION_POINTER_INDEX_SHIFT;
        sendAt(board,start,0,MotionEvent.ACTION_DOWN,y,w*.45f);
        sendAt(board,start,1,MotionEvent.ACTION_POINTER_DOWN|second,y,w*.45f,w*1.1f);
        sendAt(board,start,2,MotionEvent.ACTION_MOVE,y,w*.12f,w*1.45f);
        assertTrue("pinch must stay on the first tile",transform(texture,Matrix.MSCALE_X)>1.8f);
        assertEquals(1f,transform(neighbour,Matrix.MSCALE_X),.02f);
        sendAt(board,start,3,MotionEvent.ACTION_POINTER_UP|second,y,w*.12f,w*1.45f);
        float left=transform(texture,Matrix.MTRANS_X);
        sendAt(board,start,4,MotionEvent.ACTION_MOVE,y,w*.42f);
        assertTrue("one finger continues to pan",transform(texture,Matrix.MTRANS_X)>left);
        sendAt(board,start,5,MotionEvent.ACTION_UP,y,w*.42f);
        shadowOf(Looper.getMainLooper()).idle();
    }
    static float transform(TextureView texture,int field) {
        float[] data=new float[9];
        texture.getTransform(new Matrix()).getValues(data);
        return data[field];
    }
    static void checkNavigation(View root) {
        View next=description(root,"Next page");
        int[] where=new int[2];
        next.getLocationInWindow(where);
        int space=root.getHeight()-where[1]-next.getHeight();
        assertTrue("Navigation gap "+space,space>=0 && space<=16);
    }
    static int[] middle(View v) {
        int[] p=new int[2];
        v.getLocationOnScreen(p);
        p[0]+=v.getWidth()/2;
        p[1]+=v.getHeight()/2;
        return p;
    }
    static void reorderGesture(View root,View start,View end,boolean hold,boolean cancel) {
        long t=SystemClock.uptimeMillis();
        int[] from=middle(start);
        sendAt(root,t,0,MotionEvent.ACTION_DOWN,from[1],from[0]);
        if(hold) {
            // A ScrollView schedules the tap first, then the long press.
            // Let the host process frames and both delayed callbacks.
            for(int elapsed=0;elapsed<ViewConfiguration.getLongPressTimeout()+400 &&
                    search(root,"Arrange cameras")==null;elapsed+=50)
                shadowOf(Looper.getMainLooper()).idleFor(java.time.Duration.ofMillis(50));
            assertNotNull("Long press",search(root,"Arrange cameras"));
        }
        int[] to=middle(end);
        if(end!=start) sendAt(root,t,32,MotionEvent.ACTION_MOVE,to[1],to[0]);
        sendAt(root,t,33,cancel?MotionEvent.ACTION_CANCEL:MotionEvent.ACTION_UP,to[1],to[0]);
        shadowOf(Looper.getMainLooper()).idle();
    }
    static void tapRow(View root,String label) {
        View row=description(root,label);
        assertNotNull("Missing row "+label,row);
        ListView list=(ListView)row.getParent();
        int index=list.getPositionForView(row);
        assertTrue(list.performItemClick(row,index,list.getItemIdAtPosition(index)));
        shadowOf(Looper.getMainLooper()).idle();
    }
    static void assertInside(View view,View parent) {
        Rect bounds=new Rect(),window=new Rect();
        assertTrue(view.getGlobalVisibleRect(bounds));
        assertTrue(parent.getGlobalVisibleRect(window));
        assertTrue(window.contains(bounds));
        assertEquals(view.getWidth(),bounds.width());
        assertEquals(view.getHeight(),bounds.height());
    }
    static View dialog() {
        Dialog d=ShadowDialog.getLatestDialog();
        assertTrue(d.isShowing());
        return d.findViewById(android.R.id.content);
    }
    static void checkTileActions(View root) {
        for(TextureView texture:textures(root)) {
            LinearLayout card=(LinearLayout)texture.getParent().getParent();
            ViewGroup footer=(ViewGroup)card.getChildAt(1);
            for(int i=0;i<footer.getChildCount();i++) {
                View action=footer.getChildAt(i);
                assertTrue(action.getWidth()>=48 && action.getHeight()>=48);
            }
        }
    }
    static SurfaceView findSurface(View view) {
        if(view instanceof SurfaceView) return (SurfaceView)view;
        if(view instanceof ViewGroup) {
            ViewGroup g=(ViewGroup)view;
            for(int i=0;i<g.getChildCount();i++) {
                SurfaceView item=findSurface(g.getChildAt(i));
                if(item!=null) return item;
            }
        }
        return null;
    }
    // Exercise the non-demo naming path without admitting a real stream.
    public static final class NamedWall extends CameraWall {
        void showExamples() throws Exception {
            cameras=new org.json.JSONArray();
            for(int i=1;i<=6;i++) {
                cameras.put(new org.json.JSONObject().put("id","example-"+i)
                    .put("name","North entrance corridor "+i)
                    .put("model_name","C520WS").put("hardware_version","1.0")
                    .put("online",false));
            }
            catalogue("");
        }
        void synthetic(String user,String... ids) throws Exception {
            accountScope=catalogueScope(user,new org.json.JSONObject());
            org.json.JSONArray rows=new org.json.JSONArray();
            for(String id:ids) rows.put(new org.json.JSONObject().put("id",id)
                .put("name","Renamed "+id).put("online",false).put("model_name","C200"));
            cameras=orderCameras(rows);
            channel=0;
            catalogue("");
        }
        String sequence() {
            StringBuilder result=new StringBuilder();
            for(int i=0;i<cameras.length();i++) result.append(cameras.optJSONObject(i).optString("id"));
            return result.toString();
        }
    }
    @Test public void separateOrdersBetweenAccounts() throws Exception {
        AssetManager assets=RuntimeEnvironment.getApplication().getAssets();
        assets.getClass().getMethod("addAssetPath",String.class).invoke(assets,System.getProperty("wintapo.assets"));
        try(ActivityController<NamedWall> run=Robolectric.buildActivity(NamedWall.class)) {
            NamedWall a=run.get();
            a.setTheme(android.R.style.Theme_Material_NoActionBar);
            run.setup();
            View root=a.findViewById(android.R.id.content);
            awaitText(root,"Try offline demo");
            a.synthetic("first","A","B","C");
            draw(root,412,850,"offline");
            click(description(root,"Cameras per page"));
            click(search(dialog(),"Arrange cameras"));
            click(description(root,"Choose, Renamed A"));
            click(description(root,"Swap with, Renamed C"));
            assertEquals("ABC",a.sequence());
            click(search(root,"Save"));
            assertEquals("CBA",a.sequence());
            a.synthetic("second","B","C","A");
            assertEquals("BCA",a.sequence());
            a.synthetic("FIRST","A","D","C");
            assertEquals("CAD",a.sequence());
            a.synthetic("first","A","E","D","C","B");
            assertEquals("CBADE",a.sequence());
            draw(root,412,850,"offline-return");
            click(description(root,"Cameras per page"));
            click(search(dialog(),"Arrange cameras"));
            click(description(root,"Choose, Renamed E"));
            click(description(root,"Swap with, Renamed C"));
            a.onBackPressed();
            assertFalse(a.editingOrder());
            assertEquals("CBADE",a.sequence());
        }
        // Load from preferences in a different activity with no in-memory draft.
        try(ActivityController<NamedWall> run=Robolectric.buildActivity(NamedWall.class)) {
            NamedWall next=run.get();
            next.setTheme(android.R.style.Theme_Material_NoActionBar);
            run.setup();
            awaitText(next.findViewById(android.R.id.content),"Try offline demo");
            next.synthetic("first","E","D","A","B","C");
            assertEquals("CBADE",next.sequence());
            next.synthetic("second","E","D","A","B","C");
            assertEquals("EDABC",next.sequence());
        }
    }
    @Test public void arrange() throws Exception {
        AssetManager assets=RuntimeEnvironment.getApplication().getAssets();
        assets.getClass().getMethod("addAssetPath",String.class).invoke(assets,System.getProperty("wintapo.assets"));
        codec(assets);
        try(ActivityController<PhoneActivity> run=Robolectric.buildActivity(PhoneActivity.class)) {
            PhoneActivity a=run.get();
            a.setTheme(android.R.style.Theme_Material_NoActionBar);
            run.setup();
            View root=a.findViewById(android.R.id.content);
            click(awaitText(root,"Try offline demo"));
            draw(root,412,850,"order-before");
            run.windowFocusChanged(true);
            List<TextureView> views=textures(root);
            connect(views);
            awaitText(root,"6 / 6 active");
            for(int i=0;i<views.size();i++) ((View)views.get(i).getParent()).setBackground(
                new android.graphics.drawable.BitmapDrawable(a.getResources(),samples.get(i)));
            View first=(View)views.get(0).getParent(),third=(View)views.get(2).getParent();
            pinch(first,true);
            assertFalse(first.performLongClick());
            assertFalse(a.editingOrder());
            pinch(first,false);
            reorderGesture(root,third,first,true,false);
            draw(root,412,850,"order-swapped");
            assertTrue("Hold and drag should enter edit mode",a.editingOrder());
            assertNotNull(description(root,"Choose, Garage, position 1"));
            assertNotNull(description(root,"Choose, Front gate, position 3"));
            assertNotNull(description(root,"Choose, Living room, position 2"));
            assertEquals(6,workers.size());
            click(description(root,"Undo"));
            draw(root,412,850,"order-reverted");
            assertNotNull(description(root,"Choose, Garage, position 3"));
            reorderGesture(root,description(root,"Choose, Front gate"),description(root,"Choose, Garage"),false,false);
            assertNotNull(description(root,"Choose, Front gate, position 3"));
            click(description(root,"Undo"));
            click(description(root,"Choose, Garage,"));
            draw(root,412,850,"order-selected");
            draw(root,320,580,"order-narrow");
            draw(root,850,360,"order-wide");
            draw(root,412,850,"order-again");
            click(description(root,"Swap with, Front gate"));
            click(search(root,"Cancel"));
            draw(root,412,850,"order-cancel");
            assertNotNull(search(root,"6 / 6 active"));
            assertEquals(views,textures(root));
            reorderGesture(root,third,third,true,false);
            assertNotNull(description(root,"Selected, Garage"));
            click(description(root,"Next page"));
            draw(root,412,850,"order-next");
            click(description(root,"Swap with, Porch"));
            draw(root,412,850,"order-next-swap");
            assertNotNull(description(root,"Choose, Garage, position 7"));
            click(description(root,"List"));
            draw(root,412,850,"order-list");
            assertEquals(0,textures(root).size());
            ViewGroup row=(ViewGroup)description(root,"Choose, Front gate");
            assertEquals(48,row.getChildAt(3).getWidth());
            reorderGesture(root,row.getChildAt(3),description(root,"Choose, Garden"),false,false);
            draw(root,412,850,"order-list-drag");
            assertNotNull(description(root,"Choose, Front gate, position 5"));
            click(description(root,"Undo"));
            draw(root,412,850,"order-list-restored");
            tapRow(root,"Choose, Garage");
            tapRow(root,"Swap with, Front gate");
            draw(root,412,850,"order-list-swap");
            assertNotNull(description(root,"Choose, Garage, position 1"));
            click(search(root,"Save"));
            draw(root,412,850,"order-saved");
            assertTrue(description((View)textures(root).get(0).getParent(),"Open camera, Garage")!=null);
            click(description(root,"Cameras per page"));
            click(search(dialog(),"4 cameras"));
            draw(root,412,850,"order-four");
            View garage=(View)textures(root).get(0).getParent();
            assertNotNull(description(garage,"Open camera, Garage"));
            inFocus=true;
            click(garage);
            SurfaceView player=findSurface(root);
            ShadowSurfaceView.FakeSurfaceHolder holder=(ShadowSurfaceView.FakeSurfaceHolder)player.getHolder();
            for(SurfaceHolder.Callback callback:holder.getCallbacks()) callback.surfaceCreated(holder);
            for(int i=0;i<100 && !focusScenes.contains(2);i++) {
                Thread.sleep(30);
                shadowOf(Looper.getMainLooper()).idle();
            }
            assertTrue("Reordered player still matches Garage",focusScenes.contains(2));
            a.onBackPressed();
            a.onBackPressed();
            click(search(root,"Try offline demo"));
            draw(root,412,850,"order-reopen");
            assertNotNull(description((View)textures(root).get(0).getParent(),"Open camera, Garage"));
            click(description(root,"Cameras per page"));
            click(search(dialog(),"Arrange cameras"));
            draw(root,412,850,"order-menu");
            reorderGesture(root,description(root,"Choose, Garage"),description(root,"Choose, Porch"),false,true);
            assertNotNull(description(root,"Selected, Garage, position 1"));
            a.onBackPressed();
            assertFalse(a.editingOrder());
        }
    }

    @Test public void localisedOrderAndScrolling() throws Exception {
        AssetManager assets=RuntimeEnvironment.getApplication().getAssets();
        assets.getClass().getMethod("addAssetPath",String.class).invoke(assets,System.getProperty("wintapo.assets"));
        codec(assets);
        try(ActivityController<PhoneActivity> run=Robolectric.buildActivity(PhoneActivity.class)) {
            PhoneActivity a=run.get();
            a.setTheme(android.R.style.Theme_Material_NoActionBar);
            run.setup();
            View root=a.findViewById(android.R.id.content);
            click(awaitText(root,"Try offline demo"));
            draw(root,412,850,"order-settings");
            click(description(root,"Settings"));
            click(search(dialog(),"Theme  ·  System"));
            click(search(dialog(),"Light"));
            click(description(root,"Settings"));
            click(search(dialog(),"Language  ·  Bahasa Indonesia"));
            draw(root,412,850,"order-locale");
            List<TextureView> views=textures(root);
            connect(views);
            awaitText(root,"6 / 6 aktif");
            for(int i=0;i<views.size();i++)
                ((View)views.get(i).getParent()).setBackground(new android.graphics.drawable.BitmapDrawable(a.getResources(),samples.get(i)));
            assertTrue(((View)views.get(2).getParent()).performLongClick());
            draw(root,412,850,"order-id");
            assertNotNull(description(root,"Dipilih, Garasi, posisi 3"));
            click(description(root,"Tukar dengan, Gerbang"));
            draw(root,412,850,"order-id-swap");
            assertInside(description(root,"Urungkan"),root);
            draw(root,850,360,"order-id-side");
            assertInside(description(root,"Urungkan"),root);
            TextView fraction=search(root,"1 / 2");
            assertInside(fraction,root);
            assertTrue(fraction.getTextSize()>=10 && fraction.getLayout().getLineEnd(0)==fraction.length());
            byte[] png=java.nio.file.Files.readAllBytes(new File(folder,"order-id-side.png").toPath());
            Bitmap image=BitmapFactory.decodeByteArray(png,0,png.length);
            int[] centre=middle(fraction);
            int textPixels=0;
            for(int y=centre[1]-9;y<centre[1]+9;y++)
                for(int x=centre[0]-15;x<centre[0]+15;x++)
                    if(Color.green(image.getPixel(x,y))<110) textPixels++;
            assertTrue("Page number must have visible ink",textPixels>12);
            image.recycle();
            click(search(root,"Simpan"));
            draw(root,412,850,"order-id-saved");
            assertNotNull(description((View)views.get(2).getParent(),"Buka kamera, Garasi"));
            assertTrue(middle(views.get(2))[1]<middle(views.get(0))[1]);
            assertEquals(6,workers.size());
            click(description(root,"Jeda, Garasi"));
            assertEquals(View.VISIBLE,search((View)views.get(2).getParent(),"Dijeda").getVisibility());
            click(description(root,"Lanjutkan, Garasi"));
            awaitText(root,"6 / 6 aktif");
            click(description(root,"Kamera per halaman"));
            click(search(dialog(),"Atur urutan"));
            click(description(root,"Pilih, Garasi"));
            click(description(root,"Daftar"));
            draw(root,412,850,"order-id-list");
            assertNotNull(description(root,"Dipilih, Garasi, posisi 1"));
            a.onBackPressed();
            draw(root,412,850,"order-id-return");
            assertNotNull(description(root,"Dipilih, Garasi, posisi 1"));
            a.onBackPressed();
            assertFalse(a.editingOrder());
            click(description(root,"Kamera per halaman"));
            click(search(dialog(),"1 kamera"));
            draw(root,412,850,"order-page-one");
            click(description(root,"Kamera per halaman"));
            click(search(dialog(),"Atur urutan"));
            click(description(root,"Pilih, Garasi"));
            click(description(root,"Halaman berikutnya"));
            draw(root,412,850,"order-page-two");
            click(description(root,"Tukar dengan, Ruang tamu"));
            draw(root,412,850,"order-page-new");
            assertNotNull(description(root,"Pilih, Garasi, posisi 2"));
            click(search(root,"Batal"));
            draw(root,412,850,"order-page-reset");
            assertNotNull(description(root,"Buka kamera, Garasi"));
            assertNotNull(search(root,"1 / 8"));
        }
    }
    @Test public void distinguishNumberedCameras() throws Exception {
        AssetManager assets=RuntimeEnvironment.getApplication().getAssets();
        assets.getClass().getMethod("addAssetPath",String.class).invoke(assets,System.getProperty("wintapo.assets"));
        try(ActivityController<NamedWall> run=Robolectric.buildActivity(NamedWall.class)) {
            NamedWall wall=run.get();
            wall.setTheme(android.R.style.Theme_Material_NoActionBar);
            run.setup();
            View root=wall.findViewById(android.R.id.content);
            awaitText(root,"Try offline demo");
            wall.showExamples();
            for(int[] size:new int[][]{{412,850},{320,580},{850,360}}) {
                draw(root,size[0],size[1],"numbered-"+size[0]);
                List<TextureView> grid=textures(root);
                assertEquals(6,grid.size());
                for(int i=0;i<grid.size();i++) {
                    ViewGroup card=(ViewGroup)grid.get(i).getParent().getParent();
                    ViewGroup title=(ViewGroup)description(card,"Camera details, North entrance corridor "+(i+1)+",");
                    assertNotNull(title);
                    TextView label=(TextView)title.getChildAt(0);
                    assertTrue(label.getText().toString().endsWith(Integer.toString(i+1)));
                    int last=label.getLineCount()-1;
                    assertEquals("number must be on a visible line",label.length(),label.getLayout().getLineEnd(last));
                    assertTrue("label fits",label.getLayout().getLineWidth(last)<=label.getWidth()+1);
                    assertTrue(search(card,"C520WS").isShown());
                    assertTrue(search(card,"Offline").isShown());
                    assertEquals(0,card.getScrollY());
                }
            }
        }
    }
    @Test public void render() throws Exception {
        AssetManager m=RuntimeEnvironment.getApplication().getAssets();
        Object added=m.getClass().getMethod("addAssetPath",String.class).invoke(m,System.getProperty("wintapo.assets"));
        assertTrue((int)added>0); codec(m);
        try(ActivityController<PhoneActivity> run=Robolectric.buildActivity(PhoneActivity.class)) {
            run.get().setTheme(android.R.style.Theme_Material_NoActionBar);
            run.setup();
            PhoneActivity a=run.get();
            View root=a.findViewById(android.R.id.content);
            awaitText(root,"Try offline demo");
            draw(root,412,850,"sign-in");
            assertNotNull(search(root,"Try offline demo"));
            search(root,"Try offline demo").performClick();
            shadowOf(Looper.getMainLooper()).idle();
            draw(root,412,850,"loading");
            List<TextureView> views=textures(root);
            assertEquals(6,views.size());
            connect(views);
            awaitText(root,"6 / 6 active");
            // Native drawing on a JVM has no SurfaceFlinger. Use the first
            // decoded frame behind each transparent texture for visual review.
            for(int i=0;i<views.size();i++) {
                Bitmap sample=samples.get(i);
                if(sample!=null) {
                    FrameLayout picture=(FrameLayout)views.get(i).getParent();
                    picture.setBackground(new android.graphics.drawable.BitmapDrawable(a.getResources(),sample));
                }
            }
            draw(root,412,850,"portrait");
            assertEquals(6,samples.size());
            assertEquals(6,workers.size());
            assertNotNull(search(root,"6 / 6 active"));
            checkTileActions(root);
            checkNavigation(root);
            assertNotNull(search(root,"C520WS · 360p"));
            assertNull(search(root,"●  DEMO  ·  360p"));
            for(TextureView v:views) {
                ViewGroup picture=(ViewGroup)v.getParent();
                assertEquals(2,picture.getChildCount());
                assertEquals(View.GONE,picture.getChildAt(1).getVisibility());
                assertTrue(Math.abs(v.getWidth()*9f/16f-v.getHeight())<=1);
            }
            View first=(View)views.get(0).getParent();
            pinch(first,true);
            assertTrue("pinch in grid",transform(views.get(0),Matrix.MSCALE_X)>1.2f);
            assertEquals(1f,transform(views.get(1),Matrix.MSCALE_X),.02f);
            float previous=transform(views.get(0),Matrix.MTRANS_X);
            pan(first);
            assertTrue("pan in grid",transform(views.get(0),Matrix.MTRANS_X)>previous);
            pinch(first,false);
            assertEquals(1f,transform(views.get(0),Matrix.MSCALE_X),.02f);
            pinchAcrossTiles(views.get(0),views.get(1));
            pinch(first,false);
            assertEquals(1f,transform(views.get(0),Matrix.MSCALE_X),.02f);
            assertEquals(6,textures(root).size());
            assertNotNull(search(root,"6 / 6 active"));
            draw(root,392,778,"portrait-compact");
            checkNavigation(root);
            draw(root,850,360,"landscape");
            checkTileActions(root);
            draw(root,360,700,"compact");
            checkNavigation(root);
            draw(root,320,580,"narrow");
            checkTileActions(root);
            for(TextureView texture:views) {
                View card=(View)texture.getParent().getParent();
                assertTrue("narrow screen cuts off the last row",card.getBottom()<=((View)card.getParent().getParent()).getHeight());
            }
            draw(root,412,850,"portrait2");
            click(description(root,"Pause, Garage"));
            awaitText(root,"5 / 6 active");
            assertEquals(View.VISIBLE,search((View)views.get(2).getParent(),"Paused").getVisibility());
            assertNull(search((View)views.get(2).getParent().getParent(),"C500 · 360p"));
            click(search(root,"Pause all"));
            draw(root,412,850,"paused");
            click(search(root,"Resume all"));
            awaitText(root,"5 / 6 active");
            click(description(root,"Resume, Garage"));
            awaitText(root,"6 / 6 active");
            run.pause();
            run.resume();
            awaitText(root,"6 / 6 active");

            click(description(root,"Camera details, Garage"));
            View details=dialog();
            assertNotNull(search(details,"Model C500 - Hardware version 1.0"));
            inFocus=true;
            click(search(details,"Open camera"));
            assertTrue(textures(root).isEmpty());
            SurfaceView player=findSurface(root);
            assertNotNull(player);
            ShadowSurfaceView.FakeSurfaceHolder holder=(ShadowSurfaceView.FakeSurfaceHolder)player.getHolder();
            for(SurfaceHolder.Callback callback:holder.getCallbacks()) callback.surfaceCreated(holder);
            awaitText(root,"Model C500 - Hardware version 1.0");
            awaitText(root,"● DEMO");
            for(int i=0;i<100 && !focusScenes.contains(2);i++) {
                Thread.sleep(30);
                shadowOf(Looper.getMainLooper()).idle();
            }
            assertTrue("expected the Garage scene",focusScenes.contains(2));
            player.setBackground(new android.graphics.drawable.BitmapDrawable(a.getResources(),samples.get(2)));
            draw(root,412,850,"player");
            View frame=(View)player.getParent();
            pinch(frame,true);
            assertTrue("pinch in player",player.getScaleX()>1.2f);
            pan(frame);
            assertTrue("drag in player",player.getTranslationX()>0);
            draw(root,412,850,"player-zoom");
            pinch(frame,false);
            assertEquals(1f,player.getScaleX(),.02f);
            assertEquals(0f,player.getTranslationX(),1);
            pinch(frame,true);
            assertEquals(4f,player.getScaleX(),.02f);
            View reset=description(root,"400%, reset zoom");
            click(reset);
            assertEquals(View.GONE,reset.getVisibility());
            assertEquals(1f,player.getScaleX(),.02f);
            assertEquals(0f,player.getTranslationX(),1);
            assertEquals(0f,player.getTranslationY(),1);
            TextView status=search(root,"● DEMO");
            assertEquals(1,status.getLineCount());
            assertTrue(status.getLayout().getLineWidth(0)<=status.getWidth()-status.getCompoundPaddingLeft()-status.getCompoundPaddingRight()+1);
            draw(root,850,360,"player-wide");
            assertEquals(640,player.getWidth());
            assertEquals(360,player.getHeight());
            int[] photo=new int[2],next=new int[2];
            search(root,"Photo").getLocationInWindow(photo);
            search(root,"Next").getLocationInWindow(next);
            assertEquals(photo[1],next[1]);
            click(search(root,"Pause"));
            awaitText(root,"PAUSED");
            click(search(root,"Resume"));
            awaitText(root,"● DEMO");
            click(search(root,"Next"));
            awaitText(root,"Model C100 - Hardware version 5.0");
            click(search(root,"Prev"));
            awaitText(root,"Model C500 - Hardware version 1.0");
            inFocus=false;
            a.onBackPressed();
            draw(root,412,850,"return");
            assertEquals(6,textures(root).size());
            click(description(root,"Next page"));
            assertNotNull(search(root,"2 / 2"));
            assertEquals(2,textures(root).size());
            draw(root,412,850,"second");
            checkNavigation(root);
            click(description(root,"Previous page"));
            for(int count:new int[]{4,2,1,6}) {
                draw(root,412,850,"grid-before-"+count);
                click(description(root,"Cameras per page"));
                click(search(dialog(),count==1?"1 camera":count+" cameras"));
                assertEquals(count,textures(root).size());
                assertEquals(count,a.getSharedPreferences("options",0).getInt("tiles",-1));
            }
            draw(root,412,850,"grid-restored");
            click(description(root,"Settings"));
            click(search(dialog(),"Theme  ·  System"));
            click(search(dialog(),"Light"));
            draw(root,412,850,"light");
            click(description(root,"Settings"));
            click(search(dialog(),"Language  ·  Bahasa Indonesia"));
            draw(root,412,850,"indonesia");
            List<TextureView> localized=textures(root);
            connect(localized);
            awaitText(root,"6 / 6 aktif");
            for(int i=0;i<localized.size();i++) {
                FrameLayout picture=(FrameLayout)localized.get(i).getParent();
                picture.setBackground(new android.graphics.drawable.BitmapDrawable(a.getResources(),samples.get(i)));
            }
            draw(root,412,850,"indonesia-active");
            click(description(root,"Jeda semua"));
            draw(root,412,850,"indonesia-paused");
            click(description(root,"Lanjutkan semua"));
            awaitText(root,"6 / 6 aktif");
            click(description(root,"Detail kamera, Garasi"));
            assertNotNull(search(dialog(),"Model C500 - Versi perangkat keras 1.0"));
            click(search(dialog(),"Selesai"));
            a.onBackPressed();
            assertNotNull(search(root,"Coba demo offline"));
            System.out.println("API "+Build.VERSION.SDK_INT+" grid, 6 H.264 workers, focus, pauses, navigation and themes passed");
        }
    }

    @Test @Config(qualifiers="w320dp-h580dp-port-night-mdpi")
    public void largeTextScrollStopsHiddenPreviews() throws Exception {
        RuntimeEnvironment.setFontScale(1.5f);
        AssetManager m=RuntimeEnvironment.getApplication().getAssets();
        m.getClass().getMethod("addAssetPath",String.class).invoke(m,System.getProperty("wintapo.assets"));
        codec(m);
        try(ActivityController<PhoneActivity> run=Robolectric.buildActivity(PhoneActivity.class)) {
            run.get().setTheme(android.R.style.Theme_Material_NoActionBar);
            run.setup();
            View root=run.get().findViewById(android.R.id.content);
            click(awaitText(root,"Try offline demo"));
            draw(root,320,580,"large-type");
            List<TextureView> views=textures(root);
            assertEquals(6,views.size());
            checkTileActions(root);
            for(TextureView v:views) {
                if(!v.isAvailable()) v.setSurfaceTexture(new SurfaceTexture(false));
                v.getSurfaceTextureListener().onSurfaceTextureAvailable(v.getSurfaceTexture(),v.getWidth(),v.getHeight());
            }
            awaitText((View)views.get(0).getParent().getParent(),"C520WS · 360p");
            draw(root,320,580,"large-type-top");
            ViewGroup card=(ViewGroup)views.get(0).getParent().getParent();
            ScrollView viewport=(ScrollView)card.getParent().getParent();
            assertTrue(viewport.getChildAt(0).getHeight()>viewport.getHeight());
            viewport.scrollTo(0,viewport.getChildAt(0).getHeight());
            assertTrue(viewport.getScrollY()>0);
            assertNull(description(card,"Open camera, Front gate, DEMO"));
            awaitText((View)views.get(5).getParent().getParent(),"C200 · 360p");
            draw(root,320,580,"large-type-scrolled");
            assertTrue(!views.get(0).getLocalVisibleRect(new Rect()));
            assertTrue(views.get(5).getLocalVisibleRect(new Rect()));
            click(description(root,"Cameras per page"));
            click(search(dialog(),"Arrange cameras"));
            draw(root,320,580,"order-large-type");
            assertInside(search(root,"Cancel"),root);
            assertInside(search(root,"Save"),root);
            click(description(root,"Choose, Study"));
            click(description(root,"List"));
            draw(root,320,580,"order-large-list");
            assertNotNull(description(root,"Selected, Study"));
            click(search(root,"Cancel"));
            assertFalse(run.get().editingOrder());
        } finally { RuntimeEnvironment.setFontScale(1f); }
    }
}
