import java.awt.*;
import java.awt.image.BufferedImage;
import java.io.File;
import javax.imageio.ImageIO;

// Launcher artwork is generated at build time and has no runtime dependencies.
public final class Artwork {
    public static void main(String[] args) throws Exception {
        for(boolean wide:new boolean[]{false,true}) {
            if(wide && args.length>1 && "mobile".equals(args[1])) continue;
            int w=wide?320:192,h=wide?180:192;
            BufferedImage image=new BufferedImage(w,h,BufferedImage.TYPE_INT_ARGB);
            Graphics2D g=image.createGraphics();
            g.setRenderingHint(RenderingHints.KEY_ANTIALIASING,RenderingHints.VALUE_ANTIALIAS_ON);
            g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING,RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
            g.setPaint(new GradientPaint(0,0,new Color(0x1A333A),w,h,new Color(0x081119)));
            g.fillRect(0,0,w,h);
            int s=wide?68:132,x=wide?27:30,y=(h-s)/2;
            g.setPaint(new GradientPaint(x,y,new Color(0x56EBC5),x+s,y+s,new Color(0x34C9A7)));
            g.fillRoundRect(x,y,s,s,s/2,s/2);
            g.setColor(new Color(0x082727));
            g.fillOval(x+3*s/8,y+3*s/8,s/4,s/4);
            g.setStroke(new BasicStroke(s/14f,BasicStroke.CAP_ROUND,BasicStroke.JOIN_ROUND));
            for(int a=0;a<360;a+=90) g.drawArc(x+s/5,y+s/5,3*s/5,3*s/5,a+22,46);
            if(wide) {
                g.setColor(Color.WHITE);
                g.setFont(Font.createFont(Font.TRUETYPE_FONT,
                    new File("../assets/fonts/GoogleSansFlex-SemiBold.ttf")).deriveFont(28f));
                g.drawString("WinTapo TV",110,100);
            }
            g.dispose();
            ImageIO.write(image,"png",new File(args[0],wide?"banner.png":"icon.png"));
        }
    }
}
