package io.wintapo.tv;

import android.content.*;
import android.database.Cursor;
import android.net.Uri;
import android.os.Build;
import android.os.Environment;
import android.provider.MediaStore;
import java.io.*;
import java.nio.file.Files;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.RuntimeEnvironment;
import org.robolectric.annotation.Config;
import org.robolectric.shadows.ShadowContentResolver;
import static org.junit.Assert.*;
import static org.robolectric.Shadows.shadowOf;

// Exercises the write and cleanup paths using a temporary directory and a
// test content provider. No account, streaming, real camera or gallery access.
@RunWith(RobolectricTestRunner.class)
@Config(sdk={28,29,30,35,36},manifest=Config.NONE)
public class CaptureStoreTest {
    static final byte[] PHOTO={1,2,3};
    static final byte[] VIDEO=new byte[40000];
    static class TestDownloads extends ContentProvider {
        static final Uri ITEM=Uri.parse("content://media/external/downloads/12");
        ContentValues created;
        boolean reject,deleted,published;
        ByteArrayOutputStream output;
        public boolean onCreate() { return true; }
        public Uri insert(Uri uri,ContentValues data) {
            assertEquals(MediaStore.Downloads.EXTERNAL_CONTENT_URI,uri);
            created=new ContentValues(data);
            assertEquals(1,created.getAsInteger("is_pending").intValue());
            assertEquals("Download/WinTapo",created.getAsString("relative_path"));
            output=new ByteArrayOutputStream();
            shadowOf(getContext().getContentResolver()).registerOutputStream(ITEM,output);
            published=deleted=false;
            return ITEM;
        }
        public int update(Uri uri,ContentValues data,String where,String[] args) {
            assertEquals(ITEM,uri);
            assertTrue(output.size()>0);
            assertEquals(0,data.getAsInteger("is_pending").intValue());
            published=!reject;
            return published?1:0;
        }
        public int delete(Uri uri,String where,String[] args) { assertEquals(ITEM,uri); deleted=true; return 1; }
        public String getType(Uri uri) { return null; }
        public Cursor query(Uri uri,String[] projection,String where,String[] args,String sort) { return null; }
    }

    @Test public void savePictureAndClipAndRecoverFromWriteFailure() throws Exception {
        Context ctx=RuntimeEnvironment.getApplication();
        File source=File.createTempFile("clip",".mp4",ctx.getCacheDir());
        VIDEO[VIDEO.length-1]=45;
        Files.write(source.toPath(),VIDEO);
        File invalid=new File(ctx.getCacheDir(),"missing.mp4");
        if(Build.VERSION.SDK_INT<29) {
            File dir=new File(ctx.getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS),"WinTapo");
            File one=new File(CaptureStore.save(ctx,"a.png","image/png",null,PHOTO));
            assertEquals(new File(dir,"a.png"),one);
            File two=new File(CaptureStore.save(ctx,"a.png","image/png",null,new byte[]{4}));
            assertNotEquals(one,two);
            assertArrayEquals(PHOTO,Files.readAllBytes(one.toPath()));
            assertArrayEquals(new byte[]{4},Files.readAllBytes(two.toPath()));
            File clip=new File(CaptureStore.save(ctx,"a.mp4","video/mp4",source,null));
            assertArrayEquals(VIDEO,Files.readAllBytes(clip.toPath()));
            assertThrows(IOException.class,()->CaptureStore.save(ctx,"b.mp4","video/mp4",invalid,null));
            assertFalse(new File(dir,"b.mp4").exists());
        } else {
            TestDownloads downloads=new TestDownloads();
            downloads.attachInfo(ctx,null);
            ShadowContentResolver.registerProviderInternal("media",downloads);
            assertEquals("Download/WinTapo/a.png",CaptureStore.save(ctx,"a.png","image/png",null,PHOTO));
            assertTrue(downloads.published);
            assertFalse(downloads.deleted);
            assertEquals("image/png",downloads.created.getAsString("mime_type"));
            assertEquals("a.png",downloads.created.getAsString("_display_name"));
            assertArrayEquals(PHOTO,downloads.output.toByteArray());
            CaptureStore.save(ctx,"a.mp4","video/mp4",source,null);
            assertArrayEquals(VIDEO,downloads.output.toByteArray());
            assertEquals("video/mp4",downloads.created.getAsString("mime_type"));
            assertThrows(IOException.class,()->CaptureStore.save(ctx,"b.mp4","video/mp4",invalid,null));
            assertTrue(downloads.deleted);
            assertFalse(downloads.published);
            downloads.reject=true;
            assertThrows(IOException.class,()->CaptureStore.save(ctx,"b.png","image/png",null,PHOTO));
            assertTrue(downloads.deleted);
        }
        assertTrue(source.exists());
        System.out.println("Capture destination and rollback verified on API "+Build.VERSION.SDK_INT);
    }
}
