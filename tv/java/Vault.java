package io.wintapo.tv;

import android.content.Context;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import android.util.AtomicFile;
import java.io.File;
import java.io.FileOutputStream;
import java.security.KeyStore;
import java.util.Arrays;
import java.nio.charset.StandardCharsets;
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

// The session is device-specific. No password or verification code is persisted.
final class Vault {
    private static final String ALIAS = "WinTapoTvSession1";
    private final AtomicFile file;

    Vault(Context ctx) { file = new AtomicFile(new File(ctx.getNoBackupFilesDir(), "session.bin")); }

    private static KeyStore store() throws Exception {
        KeyStore store = KeyStore.getInstance("AndroidKeyStore");
        store.load(null);
        return store;
    }

    String load() throws Exception {
        if (!file.getBaseFile().isFile()) return "";
        byte[] data = file.readFully();
        if (data.length < 28) throw new IllegalStateException();
        Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
        cipher.init(Cipher.DECRYPT_MODE, store().getKey(ALIAS, null), new GCMParameterSpec(128, data, 0, 12));
        byte[] clear = cipher.doFinal(data, 12, data.length-12);
        try { return new String(clear, StandardCharsets.UTF_8); }
        finally { Arrays.fill(clear,(byte)0); }
    }

    void save(String session) throws Exception {
        SecretKey key = (SecretKey)store().getKey(ALIAS,null);
        if (key == null) {
            KeyGenerator gen = KeyGenerator.getInstance("AES","AndroidKeyStore");
            gen.init(new KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build());
            key = gen.generateKey();
        }
        Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
        cipher.init(Cipher.ENCRYPT_MODE,key);
        byte[] clear = session.getBytes(StandardCharsets.UTF_8);
        byte[] encrypted;
        try { encrypted = cipher.doFinal(clear); }
        finally { Arrays.fill(clear,(byte)0); }
        byte[] iv = cipher.getIV();
        if (iv.length != 12) throw new IllegalStateException();
        FileOutputStream out = file.startWrite();
        try {
            out.write(iv);
            out.write(encrypted);
            file.finishWrite(out);
        } catch (Exception ex) {
            file.failWrite(out);
            throw ex;
        }
    }

    void delete() throws Exception {
        file.delete();
        KeyStore keys=store();
        if(keys.containsAlias(ALIAS)) keys.deleteEntry(ALIAS);
        if (file.getBaseFile().exists()) throw new IllegalStateException();
    }
}
