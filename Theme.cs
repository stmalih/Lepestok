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




sealed class LessonPicker : Control {
 readonly string[] titles;
 readonly Action<int> choose;
 readonly Action<bool> pause;
 const int Rows=9, Row=34, TopY=68, LeftX=402, MenuWidth=348, Pad=8;
 const int HeightMenu=Rows*Row+2*Pad;
 int selected,first,hot,drag=-1;
 bool opened;
 public LessonPicker(string[] titles,Action<int> choose,Action<bool> pause){
    this.titles=titles;this.choose=choose;this.pause=pause;
    SetStyle(ControlStyles.UserPaint|ControlStyles.AllPaintingInWmPaint|ControlStyles.OptimizedDoubleBuffer|ControlStyles.ResizeRedraw|ControlStyles.Selectable,true);
    TabStop=true;Cursor=Cursors.Hand;AccessibleRole=AccessibleRole.ComboBox;
    BackColor=Mist.Base;SetBounds(436,28,314,36);
    SelectedIndex=0;
 }
 public int SelectedIndex {
    set {selected=value;AccessibleName="Выбрать урок. "+titles[value];Invalidate();}
 }
 void RefreshMenu(){Parent.Invalidate();}
 public void Expand(bool open){
    if(open==opened)return;
    opened=open;drag=-1;
    if(open){Focus();hot=selected;first=Clamp(selected-Rows/2,titles.Length-Rows);}
    pause(open);Invalidate();RefreshMenu();
 }
 static int Clamp(int x,int max){return Math.Max(0,Math.Min(max,x));}
 protected override void OnGotFocus(EventArgs e){base.OnGotFocus(e);Invalidate();}
 protected override void OnLostFocus(EventArgs e){base.OnLostFocus(e);Expand(false);Invalidate();}
 protected override void OnMouseDown(MouseEventArgs e){
    base.OnMouseDown(e);if(e.Button==MouseButtons.Left){Focus();Expand(!opened);}
 }
 void Accept(int i){Expand(false);choose(i);}
 void MoveTo(int i){
    hot=Clamp(i,titles.Length-1);
    first=Math.Max(hot-Rows+1,Math.Min(first,hot));
    RefreshMenu();
 }
 protected override bool ProcessCmdKey(ref Message m,Keys key){
    switch(key){
    case Keys.F4:case Keys.Alt|Keys.Down:Expand(!opened);return true;
    case Keys.Escape:if(opened){Expand(false);return true;}break;
    case Keys.Enter:case Keys.Space:if(opened)Accept(hot);else Expand(true);return true;
    case Keys.Up:case Keys.Down:case Keys.Home:case Keys.End:case Keys.PageDown:case Keys.PageUp:
       if(!opened)Expand(true);
       MoveTo(key==Keys.Home?0:key==Keys.End?titles.Length-1:hot+(key==Keys.Up?-1:key==Keys.Down?1:key==Keys.PageUp?-Rows:Rows));return true;
    }
    return base.ProcessCmdKey(ref m,key);
 }
 int ThumbSize {get{return Rows*Row*Rows/titles.Length;}}
 int ThumbY {get{return (Rows*Row-ThumbSize)*first/(titles.Length-Rows);}}
 void ScrollTo(int i){
    first=Clamp(i,titles.Length-Rows);
    hot=Math.Max(first,Math.Min(first+Rows-1,hot));
    RefreshMenu();
 }
 protected override void OnMouseWheel(MouseEventArgs e){
    if(!opened){base.OnMouseWheel(e);return;}
    ScrollTo(first-3*Math.Sign(e.Delta));
    if(e is HandledMouseEventArgs)((HandledMouseEventArgs)e).Handled=true;
 }
 public void Pointer(MouseEventArgs e,bool click){
    if(!opened)return;
    int x=e.X*780/Parent.ClientSize.Width-LeftX,y=e.Y*548/Parent.ClientSize.Height-TopY-Pad;
    if(drag>=0){
       if(e.Button!=MouseButtons.Left){drag=-1;return;}
       ScrollTo((int)Math.Round((y-drag)*(double)(titles.Length-Rows)/(Rows*Row-ThumbSize)));return;
    }
    if(x<0||x>=MenuWidth||y<0||y>=Rows*Row){if(click)Expand(false);return;}
    if(x>=MenuWidth-18){
       if(click){
          drag=y>=ThumbY&&y<ThumbY+ThumbSize?y-ThumbY:ThumbSize/2;
          Parent.Capture=true;Pointer(e,false);
       }
       return;
    }
    int index=first+y/Row;
    if(click)Accept(index);
    else if(hot!=index)MoveTo(index);
 }
 static void Panel(Graphics g,float x,float y,float width,float height,float r,Color top,Color bottom,Color rim){
    using(var shape=Mist.Round(x,y,width,height,r))
    using(var fill=new LinearGradientBrush(new RectangleF(x,y,width,height),top,bottom,90f))
    using(var line=new Pen(rim)){
       g.FillPath(fill,shape);g.DrawPath(line,shape);
    }
 }
 static void Caption(Graphics g,string value,int x,int y,int width,int height,Color color,float size,bool bold){
    using(var f=new Font("Segoe UI",size,bold?FontStyle.Bold:FontStyle.Regular,GraphicsUnit.Pixel))
    using(var brush=new SolidBrush(color))
    using(var format=new StringFormat{LineAlignment=StringAlignment.Center,Trimming=StringTrimming.EllipsisCharacter,FormatFlags=StringFormatFlags.NoWrap})
       g.DrawString(value,f,brush,new RectangleF(x,y,width,height),format);
 }
 protected override void OnPaint(PaintEventArgs e){
    var g=e.Graphics;g.Clear(Mist.Base);
    g.ScaleTransform(Width/314f,Height/36f);
    g.SmoothingMode=SmoothingMode.AntiAlias;g.TextRenderingHint=System.Drawing.Text.TextRenderingHint.AntiAliasGridFit;
    Panel(g,1,1,312,34,17,Color.FromArgb(74,72,90),Color.FromArgb(54,54,67),Focused||opened?Mist.Lilac:Color.FromArgb(104,102,120));
    Caption(g,(selected+1).ToString("00"),14,0,26,36,Mist.Lilac,13,true);
    Caption(g,titles[selected],42,0,238,36,Mist.Ink,14,false);
    int dy=opened?-2:2;
    using(var p=new Pen(Mist.Lilac,1.8f)){p.LineJoin=LineJoin.Round;g.DrawLines(p,new[]{new Point(287,18-dy),new Point(292,18+dy),new Point(297,18-dy)});}
 }
 public void PaintList(Graphics g){
    if(!opened)return;
    var state=g.Save();g.TranslateTransform(LeftX,TopY);
    for(int j=6;j>0;j--)using(var path=Mist.Round(-j,3-j,MenuWidth+2*j,HeightMenu+2*j,18+j))
       using(var shade=new SolidBrush(Color.FromArgb(14,0,0,0)))g.FillPath(shade,path);
    Panel(g,0,0,MenuWidth,HeightMenu,18,Color.FromArgb(253,56,55,70),Color.FromArgb(252,39,40,52),Color.FromArgb(112,111,135));
    for(int j=0;j<Rows;j++){
       int i=first+j,y=Pad+Row*j;
       bool current=i==selected;
       if(current||hot==i){
          Color a=current?Color.FromArgb(97,85,132):Color.FromArgb(71,71,87);
          Color b=current?Color.FromArgb(76,70,102):Color.FromArgb(61,62,76);
          Panel(g,8,y+1,320,Row-2,10,a,b,current?Color.FromArgb(133,118,173):a);
       }
       Caption(g,(i+1).ToString("00"),18,y,28,Row,current?Mist.Ink:Mist.Lilac,13,true);
       Caption(g,titles[i],50,y,246,Row,Mist.Ink,14,false);
       if(current)using(var pen=new Pen(Mist.Lilac,2f))g.DrawLines(pen,new[]{new Point(303,y+17),new Point(307,y+21),new Point(315,y+12)});
    }
    using(var thumb=Mist.Round(334,Pad+ThumbY,4,ThumbSize,2))
    using(var fill=new SolidBrush(Mist.Lilac))g.FillPath(fill,thumb);
    g.Restore(state);
 }
 public void EndDrag(){drag=-1;}
 public void Wheel(MouseEventArgs e){if(opened)OnMouseWheel(e);}
 public void VerifyEnd(){
    Expand(true);
    Wheel(new MouseEventArgs(MouseButtons.None,0,0,0,-120));
    if(first!=3)throw new Exception("Wheel failed");
    Message m=new Message();
    ProcessCmdKey(ref m,Keys.Escape);
    if(opened||selected!=1)throw new Exception("Escape failed");
    Expand(true);ProcessCmdKey(ref m,Keys.End);
    if(hot!=titles.Length-1||first!=titles.Length-Rows)throw new Exception("End failed");
 }
}

