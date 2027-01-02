import java.awt.*;
import java.awt.geom.*;
import java.awt.image.BufferedImage;
import java.io.File;
import javax.imageio.ImageIO;

// Adaptive launchers use the vectors in res/. Older TVs and the Leanback
// banner use the same 108-unit design on a rounded 72-unit white tile.
public final class Artwork {
    static void draw(Graphics2D g,int x,int y,int size) {
        Graphics2D c=(Graphics2D)g.create();
        c.translate(x,y);
        c.scale(size/72.0,size/72.0);
        c.setColor(Color.WHITE);
        c.fill(new RoundRectangle2D.Double(0,0,72,72,36,36));
        c.translate(-18,-18);
        c.setStroke(new BasicStroke(7.4f,BasicStroke.CAP_ROUND,BasicStroke.JOIN_ROUND));
        Path2D bracket=new Path2D.Float();
        bracket.moveTo(47,32);
        bracket.lineTo(43,32);
        bracket.curveTo(36.925,32,32,36.925,32,43);
        bracket.lineTo(32,47);
        for(int color:new int[]{0x04ac8c,0x009bcd,0x356be9,0x007d76}) {
            c.setColor(new Color(color));
            c.draw(bracket);
            c.rotate(Math.PI/2,54,54);
        }
        Area lens=new Area(new Ellipse2D.Double(40.5,40.5,27,27));
        c.setColor(new Color(0x103e60));
        c.fill(lens);
        c.setColor(new Color(0x087f96));
        lens.subtract(new Area(new Ellipse2D.Double(38,35.3,28.6,28.6)));
        c.fill(lens);
        c.setColor(Color.WHITE);
        c.fill(new Ellipse2D.Double(46.5,46.5,7,7));
        c.dispose();
    }
    public static void main(String[] args) throws Exception {
        File res=new File(args[0]);
        for(boolean banner:new boolean[]{false,true}) {
            if(banner && "mobile".equals(args[1])) continue;
            BufferedImage image=new BufferedImage(banner?320:192,banner?180:192,BufferedImage.TYPE_INT_ARGB);
            Graphics2D g=image.createGraphics();
            g.setRenderingHint(RenderingHints.KEY_ANTIALIASING,RenderingHints.VALUE_ANTIALIAS_ON);
            g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING,RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
            if(banner) {
                g.setColor(Color.WHITE);
                g.fillRect(0,0,320,180);
                draw(g,10,40,100);
                g.setColor(new Color(0x103e60));
                g.setFont(Font.createFont(Font.TRUETYPE_FONT,
                    new File("../assets/fonts/GoogleSansFlex-SemiBold.ttf")).deriveFont(30f));
                g.drawString("WinTapo TV",115,100);
            } else draw(g,0,0,192);
            g.dispose();
            File output=new File(res,banner?"drawable-xhdpi/banner.png":"mipmap-xxxhdpi/wintapo.png");
            output.getParentFile().mkdirs();
            ImageIO.write(image,"png",output);
        }
    }
}
