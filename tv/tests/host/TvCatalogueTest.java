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
