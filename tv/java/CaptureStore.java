package io.wintapo.tv;

import android.content.ContentResolver;
import android.content.ContentValues;
import android.content.Context;
import android.net.Uri;
import android.os.Build;
import android.os.Environment;
import android.provider.MediaStore;
import java.io.*;

// Both viewers write on the IO worker. PNGs arrive in memory and MP4s as
// finalised cache files. The caller owns the source until this method returns.
final class CaptureStore {
    private static final String FOLDER="WinTapo";

    static String save(Context context,String name,String mime,File source,byte[] data) throws IOException {
        if(Build.VERSION.SDK_INT>=29) return Downloads.save(context.getContentResolver(),name,mime,source,data);
        File base=context.getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS);
        if(base==null) throw new IOException("External storage unavailable");
        File dir=new File(base,FOLDER);
        if(!dir.isDirectory() && !dir.mkdirs()) throw new IOException("Capture folder unavailable");
        // Two taps can share a timestamp. Never overwrite an earlier capture.
        File target=new File(dir,name);
        int dot=name.lastIndexOf('.');
        for(int n=1;!target.createNewFile();n++) {
            if(dot<0 || n>999) throw new IOException("Cannot reserve capture name");
            target=new File(dir,name.substring(0,dot)+"_"+n+name.substring(dot));
        }
        try(OutputStream out=new FileOutputStream(target)) {
            write(source,data,out);
        } catch(IOException | RuntimeException failure) {
            target.delete();
            throw failure;
        }
        return target.getAbsolutePath();
    }

    private static void write(File source,byte[] data,OutputStream out) throws IOException {
        if(data!=null) {
            out.write(data);
            return;
        }
        byte[] buffer=new byte[16384];
        try(InputStream in=new FileInputStream(source)) {
            int n;
            while((n=in.read(buffer))>0) out.write(buffer,0,n);
        }
    }

    private static final class Downloads {
        static String save(ContentResolver resolver,String name,String mime,File source,byte[] data) throws IOException {
            String path=Environment.DIRECTORY_DOWNLOADS+"/"+FOLDER;
            ContentValues values=new ContentValues();
            values.put(MediaStore.Downloads.DISPLAY_NAME,name);
            values.put(MediaStore.Downloads.MIME_TYPE,mime);
            values.put(MediaStore.Downloads.RELATIVE_PATH,path);
            values.put(MediaStore.Downloads.IS_PENDING,1);
            Uri uri=resolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI,values);
            if(uri==null) throw new IOException("Cannot create download");
            try {
                try(OutputStream out=resolver.openOutputStream(uri)) {
                    if(out==null) throw new IOException("Output stream unavailable");
                    write(source,data,out);
                }
                values.clear();
                values.put(MediaStore.Downloads.IS_PENDING,0);
                if(resolver.update(uri,values,null,null)!=1) throw new IOException("Cannot publish download");
                return path+"/"+name;
            } catch(IOException | RuntimeException failure) {
                try { resolver.delete(uri,null,null); } catch(RuntimeException ignored) {}
                throw failure;
            }
        }
    }
}
