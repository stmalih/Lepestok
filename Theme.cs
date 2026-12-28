using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Windows.Forms;
using System.Runtime.InteropServices;
static class Mist {
 public static Color Base=Color.FromArgb(45,46,54), Panel=Color.FromArgb(54,56,68), Ink=Color.FromArgb(247,245,255), Soft=Color.FromArgb(193,189,211), Lilac=Color.FromArgb(207,189,255);
 [DllImport("dwmapi.dll")] static extern int DwmSetWindowAttribute(IntPtr h,int id,ref int v,int len);
 [DllImport("user32.dll")]static extern bool PrintWindow(IntPtr hwnd,IntPtr dc,uint flags);
 public static void Verify(Form f,string file){
 f.StartPosition=FormStartPosition.Manual;f.Location=new Point(-30000,-30000);f.ShowInTaskbar=false;f.Show();f.Refresh();
 using(var b=new Bitmap(f.ClientSize.Width,f.ClientSize.Height)){
 using(var g=Graphics.FromImage(b)){IntPtr dc=g.GetHdc();try{PrintWindow(f.Handle,dc,1);}finally{g.ReleaseHdc(dc);}}
 b.Save(file,System.Drawing.Imaging.ImageFormat.Png);
 }f.Hide();}
 public static void Style(Form form){
 form.Opacity=0.965;
 form.BackColor=Base; form.ForeColor=Ink;
 form.HandleCreated+=delegate{int dark=1,bg=0x443836;DwmSetWindowAttribute(form.Handle,20,ref dark,4);DwmSetWindowAttribute(form.Handle,35,ref bg,4);};
 }
 public static GraphicsPath Round(float x,float y,float w,float h,float r){
 GraphicsPath p=new GraphicsPath();float k=Math.Min(2*r,Math.Min(w,h));
 p.AddArc(x,y,k,k,180,90);p.AddArc(x+w-k,y,k,k,270,90);p.AddArc(x+w-k,y+h-k,k,k,0,90);p.AddArc(x,y+h-k,k,k,90,90);p.CloseFigure();return p;
 }
 public static void Button(Button b,bool accent){
 b.FlatStyle=FlatStyle.Flat;b.FlatAppearance.BorderSize=0;b.UseVisualStyleBackColor=false;
 b.Paint+=delegate(object sender,PaintEventArgs e){
 Graphics g=e.Graphics;g.Clear(b.Parent.BackColor);g.SmoothingMode=SmoothingMode.AntiAlias;
 bool hot=b.Enabled&&b.ClientRectangle.Contains(b.PointToClient(Cursor.Position));
 var c=accent?(hot?Color.FromArgb(227,219,255):Lilac):hot?Color.FromArgb(92,88,111):Color.FromArgb(70,70,83);
 using(var p=Round(1,1,b.Width-2,b.Height-2,b.Height/2))
 using(var grad=new LinearGradientBrush(b.ClientRectangle,ControlPaint.Light(c,0.12f),c,90f))
 using(var edge=new Pen(Color.FromArgb(b.Focused?175:55,255,255,255),1f)){
 g.FillPath(grad,p);g.DrawPath(edge,p);}
 TextRenderer.DrawText(g,b.Text,b.Font,b.ClientRectangle,!b.Enabled?Color.FromArgb(154,154,166):accent?Base:Ink,TextFormatFlags.VerticalCenter|TextFormatFlags.HorizontalCenter|TextFormatFlags.NoPrefix);
 };
 }
 public static void Toggle(CheckBox c){
 c.FlatStyle=FlatStyle.Flat;
 c.Paint+=delegate(object sender,PaintEventArgs e){
 Graphics g=e.Graphics;g.Clear(Base);g.SmoothingMode=SmoothingMode.AntiAlias;
 int s=Math.Max(16,c.Font.Height-2),y=(c.Height-s)/2;
 using(var p=Round(1,y,s,s,5))using(var fill=new SolidBrush(c.Checked?Lilac:Panel))using(var line=new Pen(c.Focused?Ink:Soft)){
 g.FillPath(fill,p);g.DrawPath(line,p);}
 if(c.Checked)using(var pen=new Pen(Base,2f)){g.DrawLines(pen,new[]{new PointF(s*.26f,y+s*.5f),new PointF(s*.47f,y+s*.72f),new PointF(s*.83f,y+s*.29f)});}
 TextRenderer.DrawText(g,c.Text,c.Font,new Rectangle(s+12,0,c.Width-s-12,c.Height),Ink,TextFormatFlags.Left|TextFormatFlags.VerticalCenter|TextFormatFlags.NoPrefix|TextFormatFlags.WordBreak);
 };
 }
}




sealed class LessonPicker:ComboBox {
 protected override void WndProc(ref Message m){
 bool paint=m.Msg==15,print=(m.Msg==0x317||m.Msg==0x318)&&m.WParam!=IntPtr.Zero;
 base.WndProc(ref m);
 if(!IsDisposed&&IsHandleCreated&&(paint||print)){
 using(var g=paint?CreateGraphics():Graphics.FromHdc(m.WParam)){
 g.Clear(Mist.Base);g.SmoothingMode=SmoothingMode.AntiAlias;
 using(var shape=Mist.Round(1,1,Width-2,Height-2,Height/2))
 using(var b=new SolidBrush(Color.FromArgb(68,68,82)))
 using(var edge=new Pen(Focused?Mist.Lilac:Color.FromArgb(99,99,112))){
 g.FillPath(b,shape);g.DrawPath(edge,shape);}
 int x=Width-19,y=Height/2;
 using(var pen=new Pen(Mist.Lilac,1.8f))g.DrawLines(pen,new[]{new Point(x-4,y-2),new Point(x,y+2),new Point(x+4,y-2)});
 TextRenderer.DrawText(g,Text,Font,new Rectangle(13,0,Width-45,Height),Mist.Ink,TextFormatFlags.VerticalCenter|TextFormatFlags.EndEllipsis|TextFormatFlags.NoPrefix);
 }
 }
 }
}
