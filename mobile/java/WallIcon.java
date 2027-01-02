package com.gantech.wintapo.mobile;

import android.graphics.Canvas;
import android.graphics.ColorFilter;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.PixelFormat;
import android.graphics.drawable.Drawable;

// Small vector controls share a 24-unit view box. No font-specific glyphs.
final class WallIcon extends Drawable {
    enum Shape { MARK,SETTINGS,GRID,DOWN,PLAY,PAUSE,RETRY,PREVIOUS,NEXT,BACK,PHOTO,SOUND,MUTE,RECORD,STOP,
        GRIP,CHECK,LIST,SWAP,UNDO }
    private final Shape shape;
    private final Paint ink=new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Path path=new Path();
    private final int pixels;
    WallIcon(Shape shape,int colour,int pixels) {
        this.shape=shape;
        this.pixels=pixels;
        ink.setColor(colour);
        ink.setStrokeWidth(1.8f);
        ink.setStrokeJoin(Paint.Join.ROUND);
        ink.setStrokeCap(Paint.Cap.ROUND);
        setBounds(0,0,pixels,pixels);
    }
    @Override public int getIntrinsicWidth() {return pixels;}
    @Override public int getIntrinsicHeight() {return pixels;}
    @Override public void setAlpha(int alpha) {ink.setAlpha(alpha);invalidateSelf();}
    @Override public void setColorFilter(ColorFilter filter) {ink.setColorFilter(filter);invalidateSelf();}
    @Override public int getOpacity() {return PixelFormat.TRANSLUCENT;}
    @Override public void draw(Canvas c) {
        int save=c.save(),colour=ink.getColor();
        c.translate(getBounds().left,getBounds().top);
        c.scale(getBounds().width()/24f,getBounds().height()/24f);
        ink.setStyle(Paint.Style.STROKE);
        path.reset();
        switch(shape) {
            case MARK:
                c.scale(1f/3,1f/3);
                ink.setStyle(Paint.Style.FILL);
                ink.setColor(0xffffffff);
                c.drawRoundRect(0,0,72,72,18,18,ink);
                c.translate(-18,-18);
                ink.setStyle(Paint.Style.STROKE);
                ink.setStrokeWidth(7.4f);
                path.moveTo(47,32); path.lineTo(43,32);
                path.cubicTo(36.925f,32,32,36.925f,32,43); path.lineTo(32,47);
                for(int tint:new int[]{0xff04ac8c,0xff009bcd,0xff356be9,0xff007d76}) {
                    ink.setColor(tint); c.drawPath(path,ink); c.rotate(90,54,54);
                }
                path.reset();
                ink.setStyle(Paint.Style.FILL);
                ink.setColor(0xff103e60); c.drawCircle(54,54,13.5f,ink);
                path.addCircle(54,54,13.5f,Path.Direction.CW);
                c.clipPath(path); path.reset();
                c.save();
                path.addCircle(52.3f,49.6f,14.3f,Path.Direction.CW);
                c.clipOutPath(path); path.reset();
                ink.setColor(0xff087f96); c.drawCircle(54,54,13.5f,ink);
                c.restore();
                ink.setColor(0xffffffff); c.drawCircle(50,50,3.5f,ink);
                break;
            case SETTINGS:
                for(int i=0;i<8;i++) {
                    c.drawLine(12,2.5f,12,4.5f,ink);
                    c.rotate(45,12,12);
                }
                c.drawCircle(12,12,7.4f,ink); c.drawCircle(12,12,3,ink);
                break;
            case GRID:
                for(int x=3;x<=13;x+=10) for(int y=3;y<=13;y+=10)
                    c.drawRoundRect(x,y,x+7,y+7,1.5f,1.5f,ink);
                break;
            case GRIP:
                ink.setStyle(Paint.Style.FILL);
                for(int x=9;x<=15;x+=6) for(int y=5;y<=19;y+=7) c.drawCircle(x,y,1.65f,ink);
                break;
            case CHECK:
                path.moveTo(4,12);path.lineTo(10,18);path.lineTo(21,6);break;
            case LIST:
                for(int y=5;y<=19;y+=7) {
                    c.drawCircle(3.5f,y,.65f,ink); c.drawLine(8,y,21,y,ink);
                }
                break;
            case SWAP:
                path.moveTo(3,8);path.lineTo(21,8);path.lineTo(17,4);
                path.moveTo(21,16);path.lineTo(3,16);path.lineTo(7,20);break;
            case UNDO:
                path.moveTo(8,4);path.lineTo(3,9);path.lineTo(8,14);
                path.moveTo(3,9);path.lineTo(15,9);path.cubicTo(23,9,23,20,15,20);path.lineTo(10,20);break;
            case PREVIOUS: case NEXT: case DOWN:
                if(shape==Shape.PREVIOUS) c.rotate(90,12,12);
                if(shape==Shape.NEXT) c.rotate(-90,12,12);
                path.moveTo(6,9); path.lineTo(12,15); path.lineTo(18,9); break;
            case PAUSE:
                ink.setStyle(Paint.Style.FILL);
                c.drawRoundRect(5.5f,4,10,20,1.5f,1.5f,ink);
                c.drawRoundRect(14,4,18.5f,20,1.5f,1.5f,ink); break;
            case PLAY:
                ink.setStyle(Paint.Style.FILL);
                path.moveTo(6,3.5f);path.lineTo(20,12);path.lineTo(6,20.5f);path.close();break;
            case RETRY:
                c.drawArc(4,4,20,20,-53,285,false,ink);
                path.moveTo(14,4); path.lineTo(20,4);path.lineTo(20,10);break;
            case BACK:
                c.drawLine(4,12,20,12,ink);
                path.moveTo(11,5);path.lineTo(4,12);path.lineTo(11,19);break;
            case PHOTO:
                c.drawCircle(12,13,3.4f,ink);
                path.moveTo(3,7);path.lineTo(8,7);path.lineTo(10,4);path.lineTo(14,4);
                path.lineTo(16,7);path.lineTo(21,7);path.lineTo(21,20);path.lineTo(3,20);path.close();break;
            case SOUND: case MUTE:
                path.moveTo(3,9);path.lineTo(7,9);path.lineTo(12,5);path.lineTo(12,19);
                path.lineTo(7,15);path.lineTo(3,15);path.close();
                if(shape==Shape.SOUND) {
                    c.drawArc(7,6,18,18,-42,84,false,ink);
                    c.drawArc(5,3,21.5f,21,-42,84,false,ink);
                } else {
                    c.drawLine(16,9,21,15,ink);c.drawLine(16,15,21,9,ink);
                }
                break;
            case RECORD:
                c.drawCircle(12,12,8.5f,ink);
                ink.setStyle(Paint.Style.FILL);c.drawCircle(12,12,4.5f,ink);break;
            case STOP:
                ink.setStyle(Paint.Style.FILL);c.drawRoundRect(5,5,19,19,2,2,ink);break;
        }
        c.drawPath(path,ink);
        ink.setColor(colour);
        c.restoreToCount(save);
    }
}
