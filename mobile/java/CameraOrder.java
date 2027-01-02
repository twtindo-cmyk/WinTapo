package com.gantech.wintapo.mobile;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;

// Indices point into a fixed catalogue for the duration of one edit. Neither
// the player nor saved preferences observe a partial rearrangement.
final class CameraOrder {
    private final int[] indices;
    private final ArrayDeque<int[]> changes=new ArrayDeque<>();
    final int origin;
    int selected=-1;
    boolean list;

    CameraOrder(int count,int first) {
        indices=new int[count];
        for(int i=0;i<count;i++) indices[i]=i;
        origin=first;
    }
    int at(int position) { return indices[position]; }
    boolean canUndo() { return !changes.isEmpty(); }
    void swap(int a,int b) {
        if(a==b) return;
        exchange(a,b);
        // A change takes two integers, independent of the size of the account.
        changes.push(new int[]{a,b});
    }
    int[] undo() {
        int[] move=changes.pop();
        exchange(move[0],move[1]);
        return move;
    }
    private void exchange(int a,int b) {
        int tmp=indices[a];
        indices[a]=indices[b];
        indices[b]=tmp;
        selected=-1;
    }

    // Store only account-scoped digests. Names, online state and model strings
    // are presentation data, never identity. Demo and live accounts are separate.
    static String scope(String login,String saved,String terminal) {
        if(!login.trim().isEmpty()) return hash("login:"+login.trim().toLowerCase(Locale.ROOT));
        if(saved.matches("[0-9a-f]{64}")) return saved;
        // A pre-0.6 remembered session has no account name. Isolate its order
        // for the lifetime of the saved terminal instead of guessing its owner.
        return terminal.isEmpty()?"":hash("legacy:"+terminal);
    }
    static String key(String scope,String id) { return hash(scope+":"+id); }
    private static String hash(String value) {
        try {
            byte[] bytes=MessageDigest.getInstance("SHA-256").digest(value.getBytes(StandardCharsets.UTF_8));
            String digits="0123456789abcdef";
            StringBuilder s=new StringBuilder(64);
            for(byte b:bytes) s.append(digits.charAt((b&255)>>>4)).append(digits.charAt(b&15));
            return s.toString();
        } catch(NoSuchAlgorithmException impossible) { throw new AssertionError(impossible); }
    }

    // Reconcile the saved slots with a fresh (already deduplicated) cloud
    // catalogue. Temporarily missing cameras keep their relative positions.
    static final class Restored {
        final int[] positions;
        final String saved;
        Restored(String previous,List<String> current) {
            Map<String,Integer> byId=new HashMap<>();
            for(int i=0;i<current.size();i++) byId.put(current.get(i),i);
            LinkedHashSet<String> slots=new LinkedHashSet<>();
            for(String key:previous.split(",")) if(key.matches("[0-9a-f]{64}")) slots.add(key);
            slots.addAll(current);
            positions=new int[current.size()];
            int n=0;
            boolean[] seen=new boolean[current.size()];
            for(String key:slots) {
                Integer index=byId.get(key);
                if(index!=null) { positions[n++]=index; seen[index]=true; }
            }
            for(int i=0;i<current.size();i++) if(!seen[i]) positions[n++]=i;
            saved=String.join(",",slots);
        }
    }

    static String save(String previous,List<String> ordered) {
        // Refill just the slots whose cameras are present, without forgetting
        // a camera omitted by a partial refresh.
        LinkedHashSet<String> live=new LinkedHashSet<>(ordered);
        LinkedHashSet<String> old=new LinkedHashSet<>();
        for(String key:previous.split(",")) if(key.matches("[0-9a-f]{64}")) old.add(key);
        List<String> result=new ArrayList<>();
        int next=0;
        for(String key:old) result.add(live.contains(key)?ordered.get(next++):key);
        result.addAll(ordered.subList(next,ordered.size()));
        return String.join(",",result);
    }
}
