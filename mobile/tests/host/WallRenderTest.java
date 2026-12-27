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
@Config(sdk={28,29,30,35,36},shadows={WallRenderTest.HostSurface.class,WallRenderTest.HostPlayer.class},manifest=Config.NONE,qualifiers="w412dp-h880dp-port-night-mdpi")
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
            draw(root,850,360,"landscape");
            checkTileActions(root);
            draw(root,360,700,"compact");
            draw(root,320,580,"narrow");
            checkTileActions(root);
            for(TextureView texture:views) {
                View card=(View)texture.getParent().getParent();
                assertTrue("narrow screen cuts off the last row",card.getBottom()<=((View)card.getParent().getParent()).getHeight());
            }
            draw(root,412,850,"portrait2");
            click(description(root,"Pause, Garage"));
            awaitText(root,"5 / 6 active");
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
            awaitText((View)views.get(0).getParent(),"●  DEMO  ·  360p");
            draw(root,320,580,"large-type-top");
            ViewGroup card=(ViewGroup)views.get(0).getParent().getParent();
            ScrollView viewport=(ScrollView)card.getParent().getParent();
            assertTrue(viewport.getChildAt(0).getHeight()>viewport.getHeight());
            viewport.scrollTo(0,viewport.getChildAt(0).getHeight());
            assertTrue(viewport.getScrollY()>0);
            assertNull(description(card,"Open camera, Front gate, DEMO"));
            awaitText((View)views.get(5).getParent(),"●  DEMO  ·  360p");
            draw(root,320,580,"large-type-scrolled");
            assertTrue(!views.get(0).getLocalVisibleRect(new Rect()));
            assertTrue(views.get(5).getLocalVisibleRect(new Rect()));
        } finally { RuntimeEnvironment.setFontScale(1f); }
    }
}
