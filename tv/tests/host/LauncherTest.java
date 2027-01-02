package io.wintapo.tv;

import android.content.res.AssetManager;
import android.content.res.Resources;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.drawable.AdaptiveIconDrawable;
import android.graphics.drawable.Drawable;
import android.os.Build;
import java.io.File;
import java.io.FileOutputStream;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.RuntimeEnvironment;
import org.robolectric.annotation.Config;
import org.robolectric.annotation.GraphicsMode;
import static org.junit.Assert.*;

// Read compiled resources from the signed APK. The two sample palettes model
// a launcher's tinting, without claiming a specific manufacturer or wallpaper.
@RunWith(RobolectricTestRunner.class)
@Config(sdk={28,29,30,35,36},manifest=Config.NONE,qualifiers="mdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
public class LauncherTest {
    static Bitmap layer(Drawable drawable) {
        Bitmap frame=Bitmap.createBitmap(216,216,Bitmap.Config.ARGB_8888);
        drawable.setBounds(0,0,216,216);
        drawable.draw(new Canvas(frame));
        return frame;
    }
    @Test public void icon() throws Exception {
        Resources app=RuntimeEnvironment.getApplication().getResources();
        AssetManager assets=app.getAssets();
        int added=(int)assets.getClass().getMethod("addAssetPath",String.class).invoke(assets,System.getProperty("wintapo.assets"));
        assertTrue(added>0);
        Resources res=new Resources(assets,app.getDisplayMetrics(),app.getConfiguration());
        int id=res.getIdentifier("wintapo","mipmap",System.getProperty("wintapo.package"));
        assertNotEquals("launcher resource",0,id);
        AdaptiveIconDrawable icon=(AdaptiveIconDrawable)res.getDrawable(id,null);
        assertEquals(Color.WHITE,layer(icon.getBackground()).getPixel(108,108));
        Bitmap colour=layer(icon.getForeground());
        assertEquals(0xff103e60,colour.getPixel(108,108));
        assertEquals(0xff04ac8c,colour.getPixel(86,64));
        assertEquals(0xff009bcd,colour.getPixel(130,64));
        assertEquals(0xff356be9,colour.getPixel(130,152));
        assertEquals(0xff007d76,colour.getPixel(86,152));
        assertEquals(0,Color.alpha(colour.getPixel(100,100)));
        if(Build.VERSION.SDK_INT>=33) {
            Drawable mono=icon.getMonochrome();
            assertNotNull("Android 13 monochrome layer",mono);
            Bitmap mask=layer(mono);
            int ink=0;
            for(int y=0;y<216;y++) for(int x=0;x<216;x++) {
                int alpha=Color.alpha(mask.getPixel(x,y));
                if(alpha>127) {
                    ink++;
                    assertTrue("Outside adaptive safe circle",Math.hypot(x-107.5,y-107.5)<66);
                }
                if(alpha==0) assertTrue("Different silhouettes",Color.alpha(colour.getPixel(x,y))<32);
            }
            assertTrue("Missing monochrome artwork",ink>4000);
            Bitmap preview=Bitmap.createBitmap(504,168,Bitmap.Config.ARGB_8888);
            Canvas canvas=new Canvas(preview);
            Paint p=new Paint(Paint.ANTI_ALIAS_FLAG);
            for(int i=0;i<3;i++) {
                int x=84+168*i;
                p.setColor(new int[]{Color.WHITE,0xffc6f4dc,0xff4d3a72}[i]);
                canvas.drawCircle(x,84,72,p);
                Drawable mark=i==0?icon.getForeground():mono;
                if(i>0) mark.setTint(i==1?0xff034a39:0xffebddff);
                mark.setBounds(x-108,-24,x+108,192);
                mark.draw(canvas);
                assertEquals(p.getColor(),preview.getPixel(x,20));
                assertEquals(new int[]{0xff103e60,0xff034a39,0xffebddff}[i],preview.getPixel(x,84));
            }
            try(FileOutputStream out=new FileOutputStream(new File(System.getProperty("wintapo.out"),"launcher.png"))) {
                preview.compress(Bitmap.CompressFormat.PNG,100,out);
            }
        }
        System.out.println("Packaged launcher layers passed, API "+Build.VERSION.SDK_INT);
    }
}
