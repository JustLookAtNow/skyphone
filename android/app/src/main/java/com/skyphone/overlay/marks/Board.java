package com.skyphone.overlay.marks;

import android.app.KeyguardManager;
import android.content.Context;
import android.graphics.*;
import android.graphics.text.LineBreaker;
import android.os.SystemClock;
import android.text.*;
import android.view.*;
import java.util.*;
import java.util.function.Supplier;
import org.json.*;

final class Board extends View {
    private static final int BLUE=0xff1674ff, GREEN=0xff00bf88, GOLD=0xffffbd00;
    private final List<RectF> labels = new ArrayList<>();
    private final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final TextPaint tp=new TextPaint(Paint.ANTI_ALIAS_FLAG);
    private final LinkedHashMap<String,Mark> marks=new LinkedHashMap<>();
    private final KeyguardManager guard;
    private final RectF controlArea = new RectF();
    Supplier<Rect> controlBounds = () -> null;
    private final float dp;
    private final android.content.SharedPreferences prefs;
    private final Runnable refresh=()->invalidate();
    private static final class Mark {
        final JSONObject data;
        final String kind;
        final float w,h;
        final long born,expires;
        Mark(JSONObject msg, int duration) {
            data=msg.optJSONObject("cmd");
            kind=data.optString("type").replaceFirst("^computer[.]","");
            w=(float)msg.optDouble("w",0); h=(float)msg.optDouble("h",0);
            if (!(w>0 && h>0 && w<=8192 && h<=8192)) throw new IllegalArgumentException();
            born=SystemClock.uptimeMillis();
            expires=BoardMetrics.expiresAt(born, duration, "label".equals(kind), data.optString("text").length());
        }
    }
    Board(Context c) {
        super(c);
        prefs=c.getSharedPreferences("skyphone_prefs", Context.MODE_PRIVATE);
        dp=c.getResources().getDisplayMetrics().density;
        guard=c.getSystemService(KeyguardManager.class);
        tp.setTypeface(Typeface.create("sans-serif-medium",Typeface.NORMAL));
        setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS);
    }
    void clearMarks() { marks.clear(); removeCallbacks(refresh); invalidate(); }
    @Override protected void onDetachedFromWindow() {clearMarks(); super.onDetachedFromWindow();}
    void accept(JSONObject msg) {
        String id=msg.optString("id","");
        if (msg.has("remove")) marks.remove(msg.optString("remove"));
        if(msg.has("cmd")) {
            Mark m=new Mark(msg,prefs.getInt("marks_seconds",0));
            if(m.kind.equals("annotations.clear") || m.kind.equals("clear")) {
                String target=m.data.optString("drawing_id","");
                if(target.isEmpty()) marks.clear(); else marks.remove(target);
            } else {
                if (guard.isKeyguardLocked()) {marks.clear(); invalidate(); return;}
                marks.put(id,m);
                if(marks.size()>64) marks.remove(marks.keySet().iterator().next());
            }
        }
        invalidate();
    }
    @Override protected void onSizeChanged(int w,int h,int oldW,int oldH) {
        if (oldW>0 && oldH>0 && (w!=oldW||h!=oldH)) marks.clear();
    }
    private int color(String value,int fallback) {
        switch(value.toLowerCase(Locale.ROOT)) {
            case "red": return 0xffff394d;
            case "blue": case "primary": return BLUE;
            case "cyan": return 0xff00ccfc;
            case "green": return GREEN;
            case "yellow": return GOLD;
            case "orange": return 0xffff7200;
            case "purple": return 0xff8855ff;
            case "gray": case "secondary": return 0xff77849e;
            case "white": return Color.WHITE;
            case "black": return Color.BLACK;
            default:
                try { if(value.startsWith("#") && (value.length()==7 || value.length()==9))
                        return Color.parseColor(value.substring(0,7)); }
                catch (IllegalArgumentException ignored) {}
                return fallback;
        }
    }
    private static float num(JSONArray a,int i,float defaultValue) {
        if(a==null)return defaultValue;
        double v=a.optDouble(i,defaultValue);
        return Double.isFinite(v)?(float)Math.min(16384,Math.max(-16384,v)):defaultValue;
    }
    private static float clamp(float x,float lo,float hi){return Math.max(lo,Math.min(hi,x));}
    private void paint(int argb,float a,Paint.Style s,float width) {
        p.setStyle(s);p.setColor(argb);p.setAlpha((int)(255*clamp(a,0,1)));
        p.setStrokeWidth(width);p.setStrokeCap(Paint.Cap.ROUND);p.setStrokeJoin(Paint.Join.ROUND);
    }
    private void shape(Canvas c, Mark m,float fade) {
        JSONObject d=m.data,style=d.optJSONObject("style");
        if(style==null)style=new JSONObject();
        float sx=BoardMetrics.scale(getWidth(),m.w),sy=BoardMetrics.scale(getHeight(),m.h);
        if(!BoardMetrics.sameOrientation(sx,sy))return;
        float sw=clamp((float)style.optDouble("width",3)*sx,2.5f*dp,6*dp);
        int stroke=color(style.optString("stroke"),color(style.optString("color"),m.kind.equals("fill")?GOLD:BLUE));
        int fill=color(style.optString("fill"),stroke);
        JSONArray a=d.optJSONArray("from"),b=d.optJSONArray("to"),center=d.optJSONArray("center");
        float x=num(a,0,0)*sx,y=num(a,1,0)*sy,x2=num(b,0,0)*sx,y2=num(b,1,0)*sy;
        RectF box=new RectF(x,y,x2,y2);box.sort();
        float r=clamp((float)d.optDouble("radius",18)*sx,2*dp,Math.max(getWidth(),getHeight()));
        Path path=new Path();boolean closed=false;
        switch(m.kind) {
            case "fill":case "platter":
                paint(fill,fade*(m.kind.equals("fill")?.47f:.22f),Paint.Style.FILL,0);
                c.drawRoundRect(box,7*dp,7*dp,p); return;
            case "box":case "rect":
                path.addRoundRect(box,9*dp,9*dp,Path.Direction.CW);closed=true;break;
            case "arc":case "circle":
                float cx=num(center,0,0)*sx,cy=num(center,1,0)*sy;
                if(m.kind.equals("circle")){path.addCircle(cx,cy,r,Path.Direction.CW);closed=true;}
                else {
                    float start=(float)d.optDouble("start_degrees",0),end=(float)d.optDouble("end_degrees",360);
                    path.addArc(cx-r,cy-r,cx+r,cy+r,start,end-start);
                }
                break;
            case "line":path.moveTo(x,y);path.lineTo(x2,y2);break;
            case "polyline":
                JSONArray pts=d.optJSONArray("points");
                if(pts==null)return;
                for(int i=0;i<Math.min(pts.length(),1024);i++){
                    JSONArray pt=pts.optJSONArray(i);
                    float px=num(pt,0,0)*sx,py=num(pt,1,0)*sy;
                    if(i==0)path.moveTo(px,py);else path.lineTo(px,py);
                }
                break;
            default:return;
        }
        if(closed) {
            paint(fill,fade*(style.has("fill")?.27f:.105f),Paint.Style.FILL,0);c.drawPath(path,p);
        }
        paint(stroke==Color.WHITE?Color.BLACK:Color.WHITE,fade*.95f,Paint.Style.STROKE,sw+2.4f*dp);
        c.drawPath(path,p);
        paint(stroke,fade,Paint.Style.STROKE,sw);c.drawPath(path,p);
    }
    private void label(Canvas c,Mark m,float fade,List<RectF> occupied) {
        fade=BoardMetrics.labelAlpha(fade,prefs.getInt(BoardMetrics.REPLY_TRANSPARENCY,0));
        String text=m.data.optString("text","").trim();
        if(text.isEmpty())return;
        if(text.length()>2048)text=text.substring(0,2048);
        float pad=13*dp,padY=9*dp,margin=12*dp,top=margin,bottom=getHeight()-margin;
        WindowInsets wi=getRootWindowInsets();
        if(wi!=null){
            Insets safe=wi.getInsetsIgnoringVisibility(WindowInsets.Type.systemBars()|WindowInsets.Type.displayCutout());
            top+=safe.top;bottom-=safe.bottom;
        }
        tp.setTextSize(prefs.getInt("marks_size",16)*dp);tp.setColor(Color.WHITE);tp.setAlpha((int)(fade*255));
        int max=(int)Math.min(348*dp,getWidth()-2*(pad+margin));
        int width=Math.max(1,Math.min(max,(int)Math.ceil(Layout.getDesiredWidth(text,tp))+2));
        StaticLayout layout=StaticLayout.Builder.obtain(text,0,text.length(),tp,width)
            .setIncludePad(false).setBreakStrategy(LineBreaker.BREAK_STRATEGY_SIMPLE)
            .setLineSpacing(2*dp,1f).setEllipsize(TextUtils.TruncateAt.END)
            .setMaxLines(Math.max(1,Math.min(11,(int)((bottom-top-2*padY)/(23*dp))))).build();
        float w=width+pad*2,h=layout.getHeight()+padY*2;
        JSONArray at=m.data.optJSONArray("at");
        float left=BoardMetrics.labelPosition(num(at,0,18), BoardMetrics.scale(getWidth(),m.w), margin, getWidth()-w-margin);
        float y=BoardMetrics.labelPosition(num(at,1,m.h*.74f), BoardMetrics.scale(getHeight(),m.h), top,bottom-h);
        RectF box=new RectF(left,y,left+w,y+h);
        for(RectF other:occupied) if(RectF.intersects(box,other)){
            y=other.top-h-6*dp>=top?other.top-h-6*dp:Math.min(bottom-h,other.bottom+6*dp);
            box.offsetTo(left,y);
        }
        occupied.add(box);
        paint(0xff101829,fade,Paint.Style.FILL,0);c.drawRoundRect(box,15*dp,15*dp,p);
        paint(0xffc5e0ff,fade*.4f,Paint.Style.STROKE,dp*.7f);c.drawRoundRect(box,15*dp,15*dp,p);
        c.save();c.translate(left+pad,y+padY);layout.draw(c);c.restore();
    }
    @Override protected void onDraw(Canvas c) {
        super.onDraw(c);removeCallbacks(refresh);
        if(guard.isKeyguardLocked()){marks.clear();return;}
        long now=SystemClock.uptimeMillis(),wait=Long.MAX_VALUE;
        marks.values().removeIf(m->m.expires<=now);
        labels.clear();
        Rect bounds=controlBounds.get();
        if(bounds!=null) {
            controlArea.set(bounds);
            labels.add(controlArea);
        }
        for(int pass=0;pass<2;pass++)for(Mark m:marks.values()){
            boolean isLabel=m.kind.equals("label");
            if((pass==1)!=isLabel)continue;
            long left=m.expires-now; float alpha=Math.min(1f,left/350f);
            wait=Math.min(wait,left>350?left-350:16);
            if(isLabel)label(c,m,alpha,labels);else shape(c,m,alpha);
        }
        if(!marks.isEmpty())postDelayed(refresh,Math.min(wait,1000));
    }
}
