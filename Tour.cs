using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Windows.Forms;
using System.Diagnostics;
using System.IO;

sealed class Tour:Form {
 static readonly string[] Titles={
 "Создать стикер","Написать и сохранить","Прочитать длинный текст","Переместить и наложить","Выбрать цвет","Найти скрытый стикер","Прикрепить к объекту","Переместить вместе с папкой","Открыть через меню файла","Открепить заметку","Удалить только заметку","Установка и автозапуск","Перенос без привязки","Удаление приложения","Скрыть текст для показа экрана","Файлы в Проводнике","Файлы в Total Commander","Лаунчер и трей","Корзина и история","Настройки стикеров","Выгрузить заметки в TXT","Метки в Проводнике","Перенос в Проводник","Тема Windows","Размер с сеткой и без неё","Горячие клавиши и голос"};
 static readonly string[] Help={
 "Нажмите правой кнопкой на свободном месте рабочего стола и выберите «Создать заметку». В классическом меню ищите её в дополнительных параметрах.",
 "Щёлкните по стикеру и пишите прямо в нём. Галочка, Esc или Ctrl+Enter сохраняют текст и закрывают ввод. F2 открывает большой редактор.",
 "Наведите курсор на стикер и крутите колесо вниз или вверх. Полоса справа показывает, где вы находитесь. Открывать редактор не нужно.",
 "Зажмите левую кнопку на стикере и перетащите его. Стикеры можно накладывать друг на друга. Обычный перенос свободный. Shift позволяет обойти сетку и не прикрепить заметку к файлу.",
 "Нажмите «•••» или щёлкните по стикеру правой кнопкой. Выберите один из пяти цветов. Цвет меняется сразу.",
 "Откройте «•••» → «Все заметки». Выберите нужную строку, чтобы поднять стикер из стопки и открыть его.",
 "Перетащите стикер и отпустите кнопку, когда указатель окажется на значке папки, файла, программы или ярлыка. В углу появится маленькая метка.",
 "Потяните за сам значок папки. Метка движется вместе с ним. После переименования или переноса в другую папку привязку нужно создать заново.",
 "Нажмите правой кнопкой по самому объекту. Выберите «Лепесток» → «Открыть заметку». Если новое меню недоступно, нажмите правой кнопкой на метку.",
 "Выберите «Лепесток» → «Открепить заметку» или перетащите метку на пустое место. Текст останется на отдельном стикере.",
 "В меню объекта откройте «Лепесток» → «Удалить заметку…» и подтвердите удаление. Сам файл останется. Заметку можно восстановить из корзины лаунчера.",
 "При установке выберите папку и включите восстановление при входе в Windows. Повторить уроки можно из меню стикера.",
 "Зажмите Shift до того, как отпустите левую кнопку мыши. Даже над значком стикер останется самостоятельным. Затем отпустите Shift.",
 "Для удаления дважды щёлкните Lepestok.Uninstall.exe в папке приложения и подтвердите действие. Сохранённые тексты останутся в папке данных.",
 "Нажмите глазок рядом с «•••». Текст исчезнет со стикера и из списка заметок. Чтобы вернуть его, нажмите перечёркнутый глазок. Режим сохраняется после перезапуска и не шифрует файл.",
 "В Проводнике нажмите ПКМ по файлу или папке. Откройте «Лепесток» → «Прикрепить заметку…». Создайте новую заметку или выберите существующую. Также можно перетащить файл на стикер.",
 "В Total Commander выделите один локальный объект и нажмите Shift+F10. Выберите «Лепесток — заметка…». При повторном вызове можно открыть, открепить или удалить заметку.",
 "Дважды щёлкните ярлык «Лепесток» на рабочем столе. Слева выберите заметки на столе или с привязкой. Крестик закрывает окно. Чтобы вернуться, нажмите значок в трее рядом с часами.",
 "В корзине нажмите «Восстановить». В истории щёлкните по записи для просмотра или выберите «Вернуть копию». Текущая заметка сохранится. История ведётся с этого обновления.",
 "В лаунчере выберите «Настройки». Задайте цвет новых стикеров и шаг колеса. Можно сразу скрывать текст новых заметок и показывать лаунчер при входе в Windows.",
 "Нажмите «Выгрузить в TXT» и выберите, куда сохранить файл. У привязанных заметок будет имя файла или папки. Для скрытых записей требуется подтверждение. История и корзина не выгружаются.",
 "При работающем Лепестке значок файла с заметкой отмечен стикером. Нажмите ПКМ по файлу и выберите «Лепесток» → «Открыть заметку».",
 "Оставьте часть рабочего стола видимой. Потяните стикер на файл или папку в Проводнике и отпустите кнопку. Карточка вернётся на стол после команды «Открепить заметку».",
 "Откройте «Вид и клавиши» и нажмите «Как в Windows». Лаунчер и заметки подхватят светлую или тёмную тему и акцент системы. Для возврата выберите «Стекло».",
 "Тяните правый или нижний край стикера либо сразу угол. По умолчанию размер меняется плавно. Для шага от 1 до 4 ячеек включите сетку в разделе «Вид и клавиши». Shift временно отключает сетку.",
 "Ctrl + Alt + N создаёт заметку поверх окон. Ctrl + Alt + M вызывает голосовой ввод Windows. Для изменения сочетания нажмите его в разделе «Вид и клавиши». Если панель не открылась, нажмите Win + H."};
 readonly Timer timer=new Timer();
 readonly Stopwatch watch=new Stopwatch();
 readonly Button pause=new Button(),next=new Button(),back=new Button();
 readonly LessonPicker chapters;
 int page;
 float t;
 bool playing=true;
 Graphics g;
 static Color C(int rgb){return Color.FromArgb(255,(rgb>>16)&255,(rgb>>8)&255,rgb&255);}
 const int ink=0xf6f5ff,muted=0xc0bcd0,teal=0xcdbbff,yellow=0xffec99,mint=0xbff3d3,white=0xffffff,peach=0xffd1e3,blue=0xc6e6ff;
 public Tour(){
 Text="Лепесток  ·  Как пользоваться";ClientSize=new Size(780,548);StartPosition=FormStartPosition.CenterScreen;
 DoubleBuffered=true;Mist.Style(this);Font=new Font("Segoe UI",10);MaximizeBox=false;FormBorderStyle=FormBorderStyle.FixedDialog;AutoScaleMode=AutoScaleMode.None;
 chapters=new LessonPicker(Titles,Go,delegate(bool open){
    if(open){watch.Stop();timer.Stop();}
    else if(playing){watch.Start();timer.Start();}
 });
 Controls.Add(chapters);
 MouseMove+=delegate(object sender,MouseEventArgs e){chapters.Pointer(e,false);};
 MouseDown+=delegate(object sender,MouseEventArgs e){chapters.Pointer(e,e.Button==MouseButtons.Left);};
 MouseUp+=delegate{chapters.EndDrag();};
 MouseWheel+=delegate(object sender,MouseEventArgs e){chapters.Wheel(e);};
 Deactivate+=delegate{chapters.Expand(false);};
 Btn(back,"Назад",30,97,delegate{Go(page-1);});Btn(pause,"Пауза",137,102,delegate{Toggle();});
 Btn(new Button(),"Повторить",249,117,delegate{Go(page);});
 Btn(new Button(),"Закрыть",502,108,delegate{Close();});
 Btn(next,"Далее  →",620,130,delegate{if(page+1==Titles.Length)Close();else Go(page+1);});
 next.BackColor=Mist.Base;next.ForeColor=Mist.Ink;
 timer.Interval=25;timer.Tick+=delegate{
 t=(float)watch.Elapsed.TotalSeconds/7.6f;
 if(t>=1){if(page+1<Titles.Length)Go(page+1);else{t=1;Toggle();}}
 Invalidate(new Rectangle(0,0,Width,(int)(Height*.84f)));};
 Shown+=delegate{Go(0);};
 using(var d=CreateGraphics()){float k=Math.Min(d.DpiX/96f,Math.Min((Screen.PrimaryScreen.WorkingArea.Height-70)/548f,(Screen.PrimaryScreen.WorkingArea.Width-30)/780f));Scale(new SizeF(k,k));}
 }
 protected override void Dispose(bool disposing){if(disposing)timer.Dispose();base.Dispose(disposing);}
 void Btn(Button b,string title,int x,int w,EventHandler click){
 b.SetBounds(x,475,w,44);b.Text=title;b.FlatStyle=FlatStyle.Flat;b.FlatAppearance.BorderColor=C(0xd2dfe1);b.Click+=click;Controls.Add(b);Mist.Button(b,b==next);
 }
 void Go(int i){
 page=Math.Max(0,Math.Min(Titles.Length-1,i));chapters.SelectedIndex=page;
 t=0;watch.Restart();playing=true;timer.Start();pause.Text="Пауза";back.Enabled=page>0;next.Text=page==Titles.Length-1?"Готово":"Далее  →";Invalidate();
 }
 void Toggle(){if(t>=1&&!playing){Go(0);return;}playing=!playing;if(playing){watch.Start();timer.Start();}else{watch.Stop();timer.Stop();}pause.Text=playing?"Пауза":t>=1?"С начала":"Дальше";}
 static float Ease(float a){a=Math.Max(0,Math.Min(1,a));return a*a*(3-2*a);}
 float Q(float a,float b){return Ease((t-a)/(b-a));}
 void Box(float x,float y,float w,float h,int c,float r=0){
 if(w<=0||h<=0)return;
 using(var brush=new SolidBrush(C(c))){
 if(r==0){g.FillRectangle(brush,x,y,w,h);return;}
 using(var p=new GraphicsPath()){float d=2*Math.Min(r,Math.Min(w,h)/2);
 p.AddArc(x,y,d,d,180,90);p.AddArc(x+w-d,y,d,d,270,90);p.AddArc(x+w-d,y+h-d,d,d,0,90);p.AddArc(x,y+h-d,d,d,90,90);p.CloseFigure();g.FillPath(brush,p);}}
 }
 void TextAt(string s,float x,float y,float w,float h,float size,int c=ink,bool bold=false){
 using(var f=new Font("Segoe UI",size,bold?FontStyle.Bold:FontStyle.Regular,GraphicsUnit.Pixel))
 using(var b=new SolidBrush(C(c)))using(var sf=new StringFormat()){sf.Trimming=StringTrimming.EllipsisCharacter;g.DrawString(s,f,b,new RectangleF(x,y,w,h),sf);}
 }
 void Eye(float x,float y,bool hidden,int bg){
 using(var pen=new Pen(C(white),1.6f)){
 g.DrawBezier(pen,x-9,y,x-4,y-7,x+4,y-7,x+9,y);g.DrawBezier(pen,x-9,y,x-4,y+7,x+4,y+7,x+9,y);
 using(var br=new SolidBrush(C(white)))g.FillEllipse(br,x-2.8f,y-2.8f,5.6f,5.6f);
 if(hidden){using(var gap=new Pen(C(bg),4))g.DrawLine(gap,x-8,y-7,x+8,y+7);g.DrawLine(pen,x-8,y-7,x+8,y+7);}
 }}
 void Paper(float x,float y,int color,string txt){
 Box(x+2,y+4,168,168,0xaab5c2,14);Box(x,y,168,168,0x777782,14);Box(x+1,y+1,166,166,0x323339,13);
 Box(x+106,y+4,58,24,0x27282b,12);Box(x+10,y+12,8,8,color,4);
 Eye(x+124,y+16,false,0x27282b);TextAt("ЗАМЕТКА",x+23,y+9,82,22,11,0xcac9d3,true);TextAt("•••",x+136,y+4,30,23,16,white,true);
 TextAt(txt,x+10,y+33,150,122,17,white);
 }
 void Folder(float x,float y,bool badge){
 Box(x,y,30,22,0xe89d24,5);Box(x,y+8,68,46,0xf4af32,6);Box(x,y+16,68,39,0xffd669,5);
 TextAt("Проект",x-1,y+60,85,28,16,ink,true);
 if(badge){Box(x+46,y-4,25,25,0x292832,3);Box(x+48,y-2,21,21,yellow,2);Box(x+52,y+4,13,2,0x292832);Box(x+52,y+9,9,2,0x292832);}
 }
 void Panel(float x,float y,int w,int h){Box(x+2,y+4,w,h,0x23232c,14);Box(x,y,w,h,0x696977,14);Box(x+1,y+1,w-2,h-2,0x302f38,13);}
 void Item(float x,float y,float w,string s,bool active){
 if(active)Box(x,y,w,32,0x56536b,6);TextAt(s,x+8,y+5,w-12,26,15,ink,active);
 }
 void Pointer(float x,float y,string action,float click){
 float u=(t-click)/.105f;
 if(u>=0&&u<1)using(var pen=new Pen(Color.FromArgb((int)(220*(1-u)),0,113,96),3))g.DrawEllipse(pen,x-9-24*u,y-9-24*u,18+48*u,18+48*u);
 var st=g.Save();g.TranslateTransform(x,y);float k=u>=0&&u<.36f?.82f:1;g.ScaleTransform(k,k);
 var pts=new[]{new Point(0,0),new Point(2,27),new Point(9,20),new Point(15,32),new Point(21,29),new Point(15,17),new Point(25,16)};
 g.FillPolygon(Brushes.White,pts);using(var p=new Pen(C(0x252331),2))g.DrawPolygon(p,pts);g.Restore(st);
 if(action=="")return;
 float bx=x>530?16:575,by=12;
 Box(bx,by,128,29,0x675a91,14);TextAt(action,bx+10,by+5,118,22,13,white,true);
 }
 void Editor(string contents){
 using(var b=new SolidBrush(Color.FromArgb(145,27,51,60)))g.FillRectangle(b,0,0,720,276);
 Panel(142,23,436,230);Box(151,70,417,119,0x262730,10);Box(146,41,9,9,yellow,4);
 TextAt("Моя заметка",160,32,330,31,20,ink,true);TextAt(contents,161,85,391,100,20);
 TextAt("Автосохранение",162,209,204,29,14,muted);Box(458,198,100,38,0x585666,18);TextAt("Готово",480,206,75,25,15,white,true);
 }
 protected override void OnPaint(PaintEventArgs e){base.OnPaint(e);Draw(e.Graphics);}
 void Draw(Graphics canvas){
 g=canvas;g.Clear(Mist.Base);var saved=g.Save();g.ScaleTransform(ClientSize.Width/780f,ClientSize.Height/548f);g.SmoothingMode=SmoothingMode.AntiAlias;g.TextRenderingHint=System.Drawing.Text.TextRenderingHint.AntiAliasGridFit;
 TextAt("ЛЕПЕСТОК    /    "+(page+1).ToString("00")+"  ИЗ  "+Titles.Length,29,13,380,20,12,teal,true);
 TextAt(Titles[page],27,34,410,40,22,ink,true);
 var frame=g.Save();g.TranslateTransform(30,84);using(var border=Mist.Round(0,0,720,276,14)){g.SetClip(border);}Box(0,0,720,276,0x434554,12);
 using(var b=new SolidBrush(C(0x4b465c)))g.FillEllipse(b,400,-175,540,470);
 using(var b=new SolidBrush(C(0x364755)))g.FillEllipse(b,-110,194,735,280);
 Scene();g.Restore(frame);
 for(int i=0;i<Titles.Length;i++){Box(30+i*(720f/Titles.Length),372,720f/Titles.Length-5,4,0x545461,2);Box(30+i*(720f/Titles.Length),372,(720f/Titles.Length-5)*(i<page?1:i==page?t:0),4,teal,2);}
 TextAt(Help[page],29,391,718,76,16,ink);chapters.PaintList(g);g.Restore(saved);
 }

 void Scene(){
 float a=Q(.03f,.22f),b=Q(.32f,.64f),d=Q(.65f,.82f);
 const string note="План на пятницу\nВстреча в 15:00";
 switch(page){
 case 0:
 Folder(560,70,false);
 if(t>=.22f&&t<.67f){Panel(190,55,248,142);Item(197,63,234,"Вид                             ›",false);Item(197,95,234,"Сортировка               ›",false);Item(197,127,234,"Обновить",false);Item(197,159,234,"Создать заметку",b>.78f);}
 if(t>=.67f)Paper(190,55,yellow,"Нажмите, чтобы написать");
 Pointer(68+122*a+75*b,200-145*a+117*b,t<.32f?"ПКМ":t<.72f?"Щелчок":"",t<.45f?.22f:.67f);break;
 case 1:
 Paper(170,69,yellow,t>.82f?note:"Нажмите, чтобы написать");
 if(t>=.22f&&t<.82f){int length=(int)(note.Length*Q(.27f,.64f));Box(170,69,168,168,0x302f38,12);TextAt("Запись",181,76,80,25,14,muted,true);TextAt("✓",308,74,27,26,17,teal,true);TextAt(note.Substring(0,length)+(t*10%2<1?"│":""),181,105,149,106,16);}
 Pointer(77+157*a+84*d,195-73*a-37*d,t<.28f?"Щелчок":t<.65f?"Ввод текста":t<.86f?"Готово":"",t<.55f?.22f:.82f);break;
 case 2:
 float scroll=Q(.24f,.62f)-Q(.73f,.96f);
 Paper(256,65,yellow,"");
 var st=g.Save();g.SetClip(new Rectangle(264,97,145,119));
 string[] lines={"План на день","1. Почта","2. Созвон","3. Документы","4. Проверка","5. Покупки","6. Прогулка","7. Ужин"};
 for(int i=0;i<lines.Length;i++)TextAt(lines[i],266,97+i*20-scroll*40,143,23,15,white);
 g.Restore(st);Box(415,97,3,120,0x54525c);Box(415,97+scroll*40,3,80,0xcac9d3);
 Pointer(107+219*a,215-79*a,t<.23f?"Навести":t<.72f?"Колесо ↓":"Колесо ↑",.28f);break;
 case 3:
 Paper(392,103,blue,"Идеи для дома");Paper(80+260*b,52+19*b,yellow,note);
 Pointer(35+104*a+260*b,195-82*a+19*b,t<.23f?"Зажать ЛКМ":t<.65f?"Перетащить":"Отпустить",t<.5f?.22f:.65f);break;
 case 4:
 Paper(105,65,t>=.66f?mint:yellow,note);
 if(t>=.22f&&t<.66f){
 Panel(269,34,166,200);string[] colors={"Лимон","Мята","Небо","Персик","Сирень"};int[] paints={yellow,mint,blue,peach,0xfadaff};
 for(int i=0;i<5;i++){Item(276,44+i*37,152,"       "+colors[i],i==1&&b>.66f);Box(285,51+i*37,17,17,paints[i],8);}
 }
 Pointer(46+206*a+91*b,178-99*a+19*b,t<.31f?"Меню":t<.69f?"Выбрать цвет":"",t<.4f?.22f:.66f);break;
 case 5:
 Paper(54,48,blue,"Идеи для дома");Paper(93,78,yellow,note);
 if(t>=.22f&&t<.82f){
 Panel(255,58,172,90);Item(262,68,158,"Создать заметку",false);Item(262,103,158,"Все заметки    ›",b>.66f);
 if(b>.66f){Panel(425,96,238,93);Item(432,106,223,"1. Идеи для дома",d>.4f);Item(432,141,223,"2. План на пятницу",false);}}
 if(t>=.82f)Editor("Идеи для дома");
 Pointer(49+192*a+141*b+116*d,197-105*a+28*b,t<.3f?"Меню":t<.65f?"Все заметки":"Открыть",t<.55f?.22f:.82f);break;
 case 6:
 Folder(482,91,t>.66f);if(t<=.66f)Paper(70+372*b,53+14*b,yellow,note);
 Pointer(27+115*a+372*b,192-86*a+14*b,t<.26f?"Зажать ЛКМ":t<.66f?"На значок":"Отпустить",t<.47f?.22f:.66f);break;
 case 7:
 float z=Q(.26f,.79f);
 Folder(101+407*z,58+75*z,true);
 Pointer(30+101*a+407*z,183-94*a+75*z,t<.24f?"Зажать ЛКМ":t<.8f?"Перетащить":"Отпустить",t<.52f?.22f:.79f);break;
 case 8:case 9:case 10:
 float step=Q(.29f,.49f),sub=Q(.52f,.70f);int row=page-8;
 Folder(72,74,t<.71f||page==8||page==10&&t<.9f);
 if(t>=.22f&&t<.71f){
 Panel(116,40,184,140);Item(124,48,168,"Открыть",false);Item(124,86,168,"       Лепесток    ›",step>.7f);Box(132,94,17,17,0x292832);Box(134,96,13,13,yellow);Box(136,100,9,2,0x292832);Item(124,125,168,"Свойства",false);
 if(step>.7f){Panel(298,78,211,125);
 string[] actions={"Открыть заметку","Открепить заметку","Удалить заметку…"};
 for(int i=0;i<3;i++)Item(306,86+36*i,195,actions[i],i==row&&sub>.55f);}
 }
 if(t>=.71f){
 if(page==8)Editor(note);
 if(page==9)Paper(224,71,mint,note);
 if(page==10&&t<.9f){Panel(227,67,274,136);TextAt("Переместить в корзину?",242,86,248,36,19,ink,true);Item(258,145,86,"Да",true);Item(368,145,86,"Нет",false);}
 }
 float confirm=page==10?Q(.74f,.9f):0;
 Pointer(29+75*a+113*step+178*sub-112*confirm,202-99*a+36*row*sub-14*confirm,t<.27f?"ПКМ":t<.54f?"Лепесток":t<.72f?"Выбрать":confirm>0&&t<.91f?"Подтвердить":"",t<.5f?.22f:t<.8f?.71f:.90f);break;
 case 11:
 if(t<.68f){
 Panel(122,24,467,220);TextAt("Папка установки",145,46,300,26,17,ink,true);
 Box(144,83,300,35,0x444450,5);TextAt(t<.22f?@"C:\Программы":@"D:\Программы\Lepestok",152,90,284,25,15);
 Item(453,83,115,"Обзор…",true);Box(146,139,20,20,t<.45f?0x555566:0x7972a2,3);if(t>=.45f)TextAt("✓",147,135,23,26,17,white,true);
 TextAt("Восстанавливать при входе",174,136,390,32,17);Item(415,191,151,"Установить",true);
 float m=Q(.25f,.45f),n=Q(.48f,.67f);
 Pointer(235+255*a-334*m+322*n,180-80*a+50*m+54*n,t<.24f?"Выбрать":t<.48f?"Включить":"Установить",t<.3f?.22f:t<.55f?.45f:.67f);
 }else{
 Paper(165,64,yellow,note);Folder(477,80,true);Pointer(626-315*d,195-117*d,"Меню •••",.83f);
 if(t>.83f){Panel(319,72,200,55);Item(326,82,186,"Как пользоваться",true);}
 }break;
 case 12:
 Folder(482,91,false);
 Paper(70+372*b,53+14*b,yellow,note);
 Box(284,211,121,43,t>.37f&&t<.83f?teal:white,9);
 TextAt("⇧   Shift",303,219,94,30,18,t>.37f&&t<.83f?white:ink,true);
 Pointer(27+115*a+372*b,192-86*a+14*b,t<.26f?"Зажать ЛКМ":t<.66f?"Shift + ЛКМ":t<.83f?"Отпустить ЛКМ":"Отпустить Shift",t<.47f?.22f:.66f);break;
 case 23:{
 bool sys=t>.4f&&t<.84f;
 Box(99,22,510,226,sys?0xe9ebef:0x393c49,sys?4:18);
 Box(113,38,151,194,sys?white:0x292831,sys?4:14);
 int tone=sys?0x222222:white;
 TextAt("Лепесток",126,52,124,27,18,tone,true);
 Box(119,103,138,40,sys?0xd4e7fa:0x514f68,7);
 TextAt("Вид и клавиши",125,112,135,27,15,tone,true);
 TextAt("Тема приложения",288,60,277,28,18,tone,true);
 Box(285,104,121,40,sys?white:0x645d7b,8);Box(415,104,166,40,sys?0xc2ddff:0x474555,8);
 TextAt("Стекло",308,112,95,28,16,tone,true);TextAt("Как в Windows",430,112,143,28,16,tone,true);
 Pointer(100+79*a+319*Q(.22f,.4f)-159*Q(.66f,.84f),213-88*a,t<.22f?"Раздел":t<.64f?"Windows":"Стекло",t<.3f?.22f:t<.64f?.4f:.84f);break;}
 case 24:{
 for(int j=0;j<4;j++)for(int k=0;k<2;k++)Box(119+j*121,16+k*121,116,116,0x545269,9);
 float width=116+(t>=.39f?121:0)+(t>=.6f?121:0),height=116+(t>=.72f?121:0);
 Box(119,16,width,height,0x302f38,14);
 TextAt("Заметка",134,30,103,24,14,white,true);
 TextAt((t<.39f?"1":t<.6f?"2":"3")+" × "+(t<.72f?"1":"2"),134,64,100,32,21,teal,true);
 TextAt("◢",119+width-26,16+height-29,30,30,18,muted);
 Pointer(98+119*a+240*Q(.26f,.72f),183-70*a+121*Q(.56f,.87f),t<.23f?"Угол":t<.86f?"Тянуть":"Отпустить",t<.5f?.22f:.87f);break;}
 case 25:{
 Panel(92,29,530,215);TextAt("Вид и клавиши",116,52,429,33,20,white,true);
 TextAt("Быстрая запись",116,112,220,32,16);TextAt("Запись голосом",116,165,220,32,16);
 Item(355,107,222,"Ctrl + Alt + N",false);Item(355,159,222,"Ctrl + Alt + M",a>.6f);
 if(t>.36f){Box(238,41,261,191,0x24252a,14);TextAt("Голосовой ввод     ✓",256,58,224,31,17,teal,true);
 string phrase="Завтра отправить отчёт";TextAt(phrase.Substring(0,(int)(phrase.Length*Q(.47f,.92f))),256,114,225,89,18);}
 Pointer(160+277*a,216-34*a,t<.36f?"Сочетание":"Диктовать",.32f);break;}
 case 22:{
 Panel(305,16,374,235);TextAt("Проводник",328,32,280,32,19,ink,true);
 Box(451,89,64,78,0x686780,6);Box(461,108,42,5,muted);Box(461,121,31,4,muted);
 TextAt("План.txt",449,180,145,30,17,ink);
 float slide=Q(.18f,.72f);
 if(t<.72f)Paper(49+slide*357,49,yellow,note);
 else{Box(492,85,28,28,0x292832,3);Box(494,87,24,24,yellow);Box(498,94,15,3,0x292832);Box(498,101,10,3,0x292832);}
 Pointer(126+357*slide,132,t<.18f?"Зажать":t<.72f?"Тянуть":"Отпустить",t<.45f?.18f:.72f);break;}
 case 21:{
 Panel(56,15,606,240);TextAt("Проводник    /    Документы",79,33,420,32,18,ink,true);
 Box(81,70,550,1,0xd1dadc);
 for(int j=0;j<3;j++){
 int x=138+j*176;Box(x,98,63,79,0x686780,5);Box(x+8,108,46,5,muted);Box(x+8,120,34,4,muted);
 TextAt(new string[]{"Идеи.txt","План.txt","Список.txt"}[j],x-5,190,126,30,16,ink);
 if(j==1&&t>.13f){
 float q=Q(.13f,.26f);var st2=g.Save();g.TranslateTransform(x+34,129);g.ScaleTransform(Math.Max(q,.01f),Math.Max(q,.01f));Box(0,-38,38,38,0x292832,3);Box(3,-35,32,32,yellow);Box(7,-28,23,4,0x292832);Box(7,-20,17,4,0x292832);g.Restore(st2);
 }}
 if(t>.36f&&t<.84f){Panel(357,92,155,100);Item(362,100,144,"Открыть",false);Item(362,141,144,"Лепесток    ›",b>.45f);
 if(b>.45f){Panel(487,129,212,61);Item(493,142,198,"Открыть заметку",d>.45f);}}
 if(t>=.84f)Editor(note);
 Pointer(116+228*Q(.05f,.36f)+78*Q(.37f,.58f)+139*d,210-87*Q(.05f,.36f)+34*b,t<.36f?"ПКМ":t<.65f?"Лепесток":t<.84f?"Открыть":"",t<.5f?.36f:.84f);break;}
 case 20:{
 Panel(80,22,540,228);Box(80,22,178,228,0x252531,8);
 TextAt("Лепесток",97,37,148,30,20,yellow,true);TextAt("Все заметки",97,81,143,26,16,white,true);
 Box(92,185,155,34,0x555169,14);TextAt("Выгрузить в TXT",103,192,146,26,15,ink,true);
 TextAt("План на завтра",277,51,290,27,19,ink,true);TextAt("Черновик статьи.docx",277,91,297,28,16);
 if(t>.22f&&t<.67f){Panel(183,54,386,162);TextAt("Сохранить как",203,69,330,30,18,ink,true);Box(203,109,343,34,0x444450,5);TextAt("Лепесток — заметки.txt",216,115,300,24,16);Item(400,163,146,"Сохранить",true);}
 if(t>=.67f){Panel(188,37,417,201);TextAt("Лепесток — заметки.txt",208,51,360,29,18,teal,true);TextAt("Заметка 1\nПлан на завтра\n\nЗаметка 2\nПривязка: Черновик статьи.docx\nВычитать статью",209,88,382,146,16);}
 Pointer(50+110*a+298*b,96+107*a-24*b,t<.25f?"Выгрузить":t<.68f?"Сохранить":"Один файл",t<.4f?.22f:.67f);break;}
 case 17:case 18:case 19:{
 bool home=page==17,history=page==18;
 float m=Q(.25f,.42f),n=Q(.46f,.64f),z2=Q(.69f,.86f);
 Box(24,65,41,41,ink,6);Box(30,71,29,29,yellow);Box(35,79,18,3,0x292832);Box(35,86,13,3,0x292832);TextAt("Лепесток",9,109,92,28,14,ink,true);
 Box(0,242,720,34,0x292832);Box(583,249,20,20,yellow,3);TextAt("15:00",636,247,70,26,15,white);
 if(!home||t>.22f&&t<.65f||t>.87f){
 Box(99,13,510,217,0x393c49,14);Box(103,17,140,209,0x2d2e33,12);
 TextAt("Лепесток",110,21,130,24,16,white,true);
 string[] pages={"Все заметки","Рабочий стол","Прикреплённые","Корзина","История","Настройки"};
 int tab=home?(m>.7f?2:0):history?(z2>.2f?4:3):5;
 for(int j=0;j<6;j++){if(j==tab)Box(104,49+28*j,133,26,0x505065,10);TextAt(pages[j],109,52+28*j,129,24,13,j==tab?0xcbbaff:0xc9c9d3,true);}
 TextAt(pages[tab],254,26,283,31,18,white,true);TextAt("×",579,14,26,29,22,white,true);
 if(tab==5){TextAt("Цвет новых стикеров",256,64,325,27,15,white);for(int j=0;j<5;j++)Box(259+j*60,95,52,22,new int[]{yellow,mint,blue,peach,0xfadaff}[j],4);
 if(m>.8f)Box(319,119,51,3,teal);TextAt("Прокрутка за один шаг колеса",256,133,335,23,15,white);
 Box(254,165,321,32,0x484754,14);Item(255,165,99,"1 строка",false);Item(358,165,103,"3 строки",n<.8f);Item(465,165,108,"5 строк",n>=.8f);}
 else if(!history||t<.65f||tab==4){
 Box(256,77,6,56,yellow);TextAt("План на пятницу",272,79,164,26,16,white,true);
 TextAt(tab==4?"Изменён текст":tab==3?"Удалена":tab==2?"Проект":"На рабочем столе",272,108,155,25,13,0xc9c9d3);
 Item(427,87,166,tab==3?"Восстановить":tab==4?"Вернуть копию":"Открыть",true);}
 else TextAt("Корзина пуста",269,107,300,33,18,white,true);
 }
 if(home)Pointer(100-55*a+119*m+423*n+5*z2,181-101*a+39*m-92*n+231*z2,t<.24f?"Два щелчка":t<.49f?"Привязки":t<.68f?"Закрыть":"Трей",t<.28f?.22f:t<.53f?.42f:t<.75f?.65f:.87f);
 else if(history)Pointer(70+93*a+329*n-329*z2,202-55*a-46*n+73*z2,t<.3f?"Корзина":t<.68f?"Вернуть":"История",t<.3f?.22f:t<.68f?.64f:.86f);
 else Pointer(96+64*a+182*m+163*n,64+136*a-95*m+75*n,t<.28f?"Настройки":t<.5f?"Цвет":"5 строк",t<.3f?.22f:t<.53f?.42f:.64f);break;}
 case 15:case 16:{
 bool tc=page==16;
 Panel(36,18,642,240);
 TextAt(tc?"Total Commander":"Проводник",52,28,320,31,17,ink,true);
 Box(53,61,tc?294:608,175,0x444450,5);
 if(tc){Box(360,61,300,175,0x444450,5);TextAt("Загрузки",372,71,180,35,15,muted);}
 Item(60,70,275,"Проект",false);Item(60,105,275,"План.txt",true);Item(60,140,275,"Бюджет.xlsx",false);
 float m=Q(.25f,.46f),n=Q(.47f,.65f);
 if(t>=.22f&&t<.67f){Panel(174,49,222,128);Item(181,59,208,"Открыть",false);
 Item(181,96,208,tc?"Лепесток — заметка…":"Лепесток                  ›",m>.55f);
 Item(181,132,208,"Свойства",false);
 if(!tc&&m>.6f){Panel(397,82,227,62);Item(403,96,215,"Прикрепить заметку…",n>.5f);}}
 if(t>=.67f&&t<.85f){Panel(247,51,326,156);Item(255,60,308,"Создать и прикрепить заметку",false);Item(255,99,308,"Прикрепить существующую",false);Item(255,140,308,"1. План на пятницу",true);}
 if(t>=.85f){if(!tc){Box(298,111,22,22,0x292832,3);Box(300,113,18,18,yellow);Box(304,118,10,2,0x292832);Box(304,123,7,2,0x292832);}TextAt("Заметка прикреплена",375,161,242,40,16,teal,true);}
 float cx=52+80*a+119*m+(tc?0:220)*n;
 Pointer(cx+(335-cx)*d,204-83*a-9*m+46*d,t<.25f?(tc?"Shift + F10":"ПКМ"):t<.68f?"Лепесток":t<.85f?"Выбрать":"Прикреплено",t<.45f?.22f:t<.74f?.67f:.85f);break;}
 case 14:{
 bool hidden=t>=.22f&&t<.81f;
 var marker=g.Save();g.TranslateTransform(228,6);g.ScaleTransform(1.55f,1.55f);
 Paper(0,0,yellow,hidden?"":note);
 if(hidden){
 Box(110,4,26,24,0x27282b);Eye(124,16,true,0x27282b);
 for(int j=0;j<4;j++)for(int k=7;k>=0;k--){
 float width=new float[]{117,133,98,68}[j];
 using(var pen=new Pen(Color.FromArgb(8+(7-k)*2,C(white)),4+1.6f*k)){pen.StartCap=LineCap.Round;pen.EndCap=LineCap.Round;g.DrawLine(pen,17,38+19*j,17+width,38+19*j);}
 }}
 g.Restore(marker);
 float away=Q(.31f,.49f)-Q(.61f,.81f);
 Pointer(116+304*a-96*away,163-132*a+92*away,t<.31f?"Скрыть текст":t<.62f?"Скрыто":t<.88f?"Показать текст":"",t<.5f?.22f:.81f);
 break;}
 case 13:
 Panel(92,30,530,211);
 TextAt("Программы   ›   Lepestok",119,48,430,33,19,ink,true);
 if(t<.82f){
 Item(111,95,487,"Лепесток    ·    Lepestok.exe",false);
 Item(111,133,487,"Lepestok.Uninstall.exe",a>.78f);
 if(t>.34f){Panel(247,67,324,145);TextAt("Удалить «Лепесток»?",268,85,270,30,19,ink,true);TextAt("Заметки сохранятся",268,116,272,25,15,muted);Item(271,158,103,"Да",d>.5f);Item(395,158,103,"Нет",false);}
 }else{Item(112,126,460,"Готово. Тексты заметок сохранены.",true);}
 Pointer(32+156*a+122*d,216-68*a+24*d,t<.4f?"Два щелчка":t<.82f?"Подтвердить":"",t<.3f?.22f:t<.5f?.32f:.82f);break;
 }
 }
 public void Verify(string dir){
 Directory.CreateDirectory(dir);Go(0);timer.Stop();Mist.Verify(this,Path.Combine(dir,"player.png"));timer.Stop();
 Go(1);chapters.Expand(true);
 if(timer.Enabled||watch.IsRunning)throw new Exception("Lesson playback did not pause");
 Mist.Verify(this,Path.Combine(dir,"picker.png"));
 chapters.VerifyEnd();Mist.Verify(this,Path.Combine(dir,"picker-end.png"));
 // Hiding the preview can dismiss the list when focus changes.
 chapters.VerifyEnd();
 chapters.Pointer(new MouseEventArgs(MouseButtons.Left,1,ClientSize.Width*500/780,ClientSize.Height*365/548,0),true);
 if(page!=Titles.Length-1)throw new Exception("Lesson selection failed");
 Go(0);timer.Stop();
 for(int i=0;i<Titles.Length;i++){
 page=i;
 foreach(float phase in new float[]{.12f,.4f,.63f,.69f,.8f,.94f}){
 t=phase;using(var bmp=new Bitmap(ClientSize.Width,ClientSize.Height))using(var canvas=Graphics.FromImage(bmp)){canvas.Clear(Mist.Base);Draw(canvas);if(phase==.69f||phase==.4f)bmp.Save(Path.Combine(dir,"lesson"+i+"-"+(int)(phase*100)+".png"),System.Drawing.Imaging.ImageFormat.Png);}
 }}
 }
}



