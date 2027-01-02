package com.gantech.wintapo.mobile;

import java.util.Arrays;
import java.util.Collections;
import java.util.Random;

public final class CameraOrderTest {
    private static void require(boolean ok) { if(!ok) throw new AssertionError(); }
    public static void main(String[] args) {
        String one=CameraOrder.scope(" User@example.invalid ","","fresh");
        String two=CameraOrder.scope("second@example.invalid","","fresh");
        require(!one.equals(two));
        require(one.equals(CameraOrder.scope("user@example.invalid","","other")));
        require(one.equals(CameraOrder.scope("",one,"session")));
        require(!one.equals(CameraOrder.scope("","invalid","old")));
        require(!CameraOrder.scope("","","old").equals(CameraOrder.scope("","","other")));
        String a=CameraOrder.key(one,"camera-a"),b=CameraOrder.key(one,"camera-b");
        String c=CameraOrder.key(one,"camera-c"),d=CameraOrder.key(one,"camera-d");
        require(!a.equals(CameraOrder.key(two,"camera-a")));
        String original=CameraOrder.save("",Arrays.asList(c,b,a));
        require(original.matches("[a-f0-9]{64}(,[a-f0-9]{64}){2}"));
        CameraOrder.Restored sorted=new CameraOrder.Restored(original,Arrays.asList(a,d,b,c));
        require(Arrays.equals(sorted.positions,new int[]{3,2,0,1}));
        require(sorted.saved.equals(original+","+d));
        CameraOrder.Restored missing=new CameraOrder.Restored(sorted.saved,Arrays.asList(d,c,a));
        require(Arrays.equals(missing.positions,new int[]{1,2,0}));
        require(missing.saved.equals(sorted.saved));
        String reordered=CameraOrder.save(missing.saved,Arrays.asList(d,a,c));
        require(reordered.equals(String.join(",",d,b,a,c)));
        require(new CameraOrder.Restored(reordered,Collections.emptyList()).saved.equals(reordered));
        require(Arrays.equals(new CameraOrder.Restored("bad,"+a+","+a,Arrays.asList(b,c,a)).positions,new int[]{2,0,1}));
        require(Arrays.equals(new CameraOrder.Restored(reordered,Arrays.asList(a,b,c,d)).positions,new int[]{3,1,0,2}));
        CameraOrder plan=new CameraOrder(1007,6);
        Random r=new Random(101);
        for(int i=0;i<2000;i++) {
            int x=r.nextInt(1007),y=r.nextInt(1007);
            int p=plan.at(x),q=plan.at(y);
            plan.swap(x,y);
            require(plan.at(x)==q && plan.at(y)==p);
        }
        while(plan.canUndo()) plan.undo();
        for(int i=0;i<1007;i++) require(plan.at(i)==i);
        System.out.println("Account isolation, missing and new IDs, refresh, 2000 swaps and undo passed");
    }
}
