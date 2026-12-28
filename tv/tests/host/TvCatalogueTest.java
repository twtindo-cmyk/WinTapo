package io.wintapo.tv;

import android.app.Dialog;
import android.content.res.AssetManager;
import android.graphics.*;
import android.os.*;
import android.view.*;
import android.widget.*;
import java.io.*;
import org.json.JSONArray;
import org.json.JSONObject;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.*;
import org.robolectric.android.controller.ActivityController;
import org.robolectric.annotation.*;
import org.robolectric.shadows.ShadowDialog;
import static org.junit.Assert.*;
import static org.robolectric.Shadows.shadowOf;

@RunWith(RobolectricTestRunner.class)
@Config(sdk={28,35},manifest=Config.NONE,qualifiers="w960dp-h540dp-land-night-mdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
public class TvCatalogueTest {
    static TextView label(View root,String value) {
        if(root instanceof TextView && value.equals(((TextView)root).getText().toString())) return (TextView)root;
        if(root instanceof ViewGroup) {
            ViewGroup group=(ViewGroup)root;
            for(int i=0;i<group.getChildCount();i++) {
                TextView view=label(group.getChildAt(i),value);
                if(view!=null) return view;
            }
        }
        return null;
    }
    static void render(View view,String name) throws IOException {
        view.measure(View.MeasureSpec.makeMeasureSpec(960,View.MeasureSpec.EXACTLY),
            View.MeasureSpec.makeMeasureSpec(540,View.MeasureSpec.EXACTLY));
        view.layout(0,0,960,540);
        Bitmap bitmap=Bitmap.createBitmap(960,540,Bitmap.Config.ARGB_8888);
        view.draw(new Canvas(bitmap));
        try(FileOutputStream out=new FileOutputStream(new File(System.getProperty("wintapo.out"),name+".png"))) {
            bitmap.compress(Bitmap.CompressFormat.PNG,100,out);
        } finally { bitmap.recycle(); }
    }
    private static void remote(MainActivity tv,int key) {
        assertTrue(tv.dispatchKeyEvent(new KeyEvent(KeyEvent.ACTION_DOWN,key)));
        assertTrue(tv.dispatchKeyEvent(new KeyEvent(KeyEvent.ACTION_UP,key)));
    }
    @Test public void remoteZoomAndPan() throws Exception {
        AssetManager assets=RuntimeEnvironment.getApplication().getAssets();
        assets.getClass().getMethod("addAssetPath",String.class).invoke(assets,System.getProperty("wintapo.assets"));
        try(ActivityController<MainActivity> run=Robolectric.buildActivity(MainActivity.class)) {
            MainActivity tv=run.get();
            tv.setTheme(android.R.style.Theme_Material_NoActionBar_Fullscreen);
            run.setup();
            View root=tv.findViewById(android.R.id.content);
            for(int i=0;i<100 && label(root,"Try offline demo")==null;i++) {
                Thread.sleep(30);
                shadowOf(Looper.getMainLooper()).idle();
            }
            assertNotNull(label(root,"Try offline demo"));
            // No TV decoder on this JVM. Use the real view hierarchy and
            // remote key dispatch with a simulated first-frame notification.
            tv.showVideo(true);
            tv.playingReady=true;
            tv.stateCard.setVisibility(View.GONE);
            tv.badgeStack.setVisibility(View.GONE);
            tv.showOsd(true,false);
            tv.prevBtn.setVisibility(View.VISIBLE);
            tv.nextBtn.setVisibility(View.VISIBLE);
            render(root,"tv-controls");
            TextView zoom=label(root,"Zoom");
            assertNotNull(zoom);
            assertTrue(zoom.isFocusable());
            assertTrue(tv.osdBar.getWidth()<=root.getWidth());
            for(int i=0;i<tv.osdBar.getChildCount();i++) {
                TextView control=(TextView)tv.osdBar.getChildAt(i);
                assertTrue(control.getText()+" is clipped",control.getRight()<=tv.osdBar.getWidth());
                assertTrue(control.getText()+" is missing",control.getLineCount()==1 && control.getScrollX()==0);
            }
            assertTrue(zoom.performClick());
            assertEquals(200,tv.zoom.percent());
            assertEquals(2f,tv.video.getScaleX(),0.001f);
            remote(tv,KeyEvent.KEYCODE_DPAD_RIGHT);
            remote(tv,KeyEvent.KEYCODE_DPAD_DOWN);
            assertTrue(tv.video.getTranslationX()<0 && tv.video.getTranslationY()<0);
            assertEquals(0,tv.channel);
            render(root,"tv-pan");
            remote(tv,KeyEvent.KEYCODE_DPAD_CENTER);
            remote(tv,KeyEvent.KEYCODE_DPAD_RIGHT);
            assertEquals(210,tv.zoom.percent());
            remote(tv,KeyEvent.KEYCODE_DPAD_LEFT);
            assertEquals(200,tv.zoom.percent());
            render(root,"tv-magnification");
            remote(tv,KeyEvent.KEYCODE_DPAD_CENTER);
            remote(tv,KeyEvent.KEYCODE_BACK);
            assertEquals(100,tv.zoom.percent());
            assertEquals(0f,tv.video.getTranslationX(),.001f);
            assertEquals(0f,tv.video.getTranslationY(),.001f);
            assertNotNull(tv.video);
            // A 4:3 source on this 16:9 TV must keep all four edges at
            // 100%. At 200% a held key must stop at the image boundary.
            tv.onPicture(640,480);
            tv.showOsd(true,false);
            render(root,"tv-4x3");
            assertEquals(720,tv.video.getWidth());
            assertEquals(540,tv.video.getHeight());
            assertEquals(120,tv.video.getLeft());
            assertTrue(zoom.performClick());
            for(int i=0;i<20;i++) remote(tv,KeyEvent.KEYCODE_DPAD_LEFT);
            assertEquals(240f,tv.video.getTranslationX(),.01f);
            remote(tv,KeyEvent.KEYCODE_DPAD_CENTER);
            for(int i=0;i<30;i++) remote(tv,KeyEvent.KEYCODE_DPAD_RIGHT);
            assertEquals(400,tv.zoom.percent());
            remote(tv,KeyEvent.KEYCODE_BACK);
            assertEquals(100,tv.zoom.percent());
            assertEquals(0,tv.channel);
            tv.onBackPressed();
            assertNull(tv.video);
            System.out.println("API "+Build.VERSION.SDK_INT+" zoom remote, pan, 10% steps, Back and exit passed");
        }
    }
    @Test public void labelsAndRemoteSettings() throws Exception {
        AssetManager assets=RuntimeEnvironment.getApplication().getAssets();
        assets.getClass().getMethod("addAssetPath",String.class).invoke(assets,System.getProperty("wintapo.assets"));
        try(ActivityController<MainActivity> run=Robolectric.buildActivity(MainActivity.class)) {
            MainActivity tv=run.get();
            tv.setTheme(android.R.style.Theme_Material_NoActionBar_Fullscreen);
            run.setup();
            View root=tv.findViewById(android.R.id.content);
            for(int i=0;i<100 && label(root,"Try offline demo")==null;i++) {
                Thread.sleep(30);
                shadowOf(Looper.getMainLooper()).idle();
            }
            assertNotNull(label(root,"Try offline demo"));
            String[] names={"Garden","Kitchen","Porch","Living room","Study","Garage"};
            tv.cameras=new JSONArray();
            for(int i=0;i<names.length;i++) {
                JSONObject c=new JSONObject().put("name",names[i]).put("id","synthetic-"+i)
                    .put("model_name",i==2?"C520WS":"C500").put("online",i<5).put("shared",i==2);
                if(i!=4) c.put("hardware_version","1.0");
                tv.cameras.put(c);
            }
            tv.catalogue("");
            render(root,"tv");
            assertNull(tv.video);
            assertNotNull(label(root,"Model C500 - Hardware version 1.0"));
            assertNotNull(label(root,"Model C500"));
            assertNotNull(label(root,"○  Offline"));
            assertNotNull(label(root,"Model C520WS - Hardware version 1.0  ·  Shared"));
            assertTrue(label(root,"Settings").performClick());
            Dialog settings=ShadowDialog.getLatestDialog();
            View content=settings.findViewById(android.R.id.content);
            assertTrue(label(content,"Refresh camera list").isFocusable());
            assertTrue(label(content,"Sign out").isFocusable());
            assertTrue(label(content,"Language  ·  Bahasa Indonesia").performClick());
            render(root,"tv-id");
            assertNotNull(label(root,"Model C500 - Versi perangkat keras 1.0"));
            assertTrue(label(root,"Setelan").performClick());
            Dialog second=ShadowDialog.getLatestDialog();
            assertTrue(label(second.findViewById(android.R.id.content),"Keluar").performClick());
            Dialog confirm=ShadowDialog.getLatestDialog();
            assertTrue(label(confirm.findViewById(android.R.id.content),"Batal").performClick());
            assertEquals(6,tv.cameras.length());
            assertNull(tv.video);
            System.out.println("API "+Build.VERSION.SDK_INT+" TV catalogue, hardware labels and settings passed");
        }
    }
}
