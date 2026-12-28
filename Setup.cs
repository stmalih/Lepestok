using System;
using System.IO;
using System.Windows.Forms;
using System.Diagnostics;
using System.Reflection;
using System.Drawing;
using System.Runtime.InteropServices;
using Microsoft.Win32;

partial class Setup : Form { public const string VersionText="2.1.3";
 static readonly string[] FileMenus={@"Software\Classes\*\shell\LepestokFile",@"Software\Classes\Directory\shell\LepestokFile"};
 const string MenuKey=@"Software\Classes\DesktopBackground\Shell\LepestokNote";
 const string Un=@"Software\Microsoft\Windows\CurrentVersion\Uninstall\Lepestok";
 const string Run=@"Software\Microsoft\Windows\CurrentVersion\Run";
 static string current {get {using(var key=Registry.CurrentUser.OpenSubKey(Un))return key==null?null:key.GetValue("InstallLocation") as string;}}
 TextBox path=new TextBox();
 CheckBox tutorial=new CheckBox();
 CheckBox startup=new CheckBox(), launch=new CheckBox();
 Button install=new Button();
 static string Quote(string s){return "\""+s+"\"";}
 static string App(string dir){return Path.Combine(dir,"Lepestok.exe");}
 static string Remover(string dir){return Path.Combine(dir,"Lepestok.Uninstall.exe");}
 static void Set(string key,string name,object value){using(var k=Registry.CurrentUser.CreateSubKey(key))k.SetValue(name,value);}
 static void StopApp(string dir){
 foreach(var p in Process.GetProcessesByName("Lepestok")){
 using(p){
 if(p.HasExited||!String.Equals(p.MainModule.FileName,App(dir),StringComparison.OrdinalIgnoreCase))continue;
 IntPtr h=FindWindow("Lepestok.Rust.Main.v1",null);
 uint id;GetWindowThreadProcessId(h,out id);
 if(h!=IntPtr.Zero&&id==p.Id)PostMessage(h,16,IntPtr.Zero,IntPtr.Zero);
 if(!p.WaitForExit(3500))throw new IOException("Закройте редактор заметки и повторите попытку.");
 }}
 }
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr FindWindow(string cls,string title);
 [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint id);
 [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h,int m,IntPtr a,IntPtr b);
 [DllImport("shell32.dll")] static extern void SHChangeNotify(int e,uint flags,IntPtr a,IntPtr b);
 static void Notify(){SHChangeNotify(0x08000000,0,IntPtr.Zero,IntPtr.Zero);}
 static string Destination(string input){
 string s=input.Trim().Replace('/','\\');
 if(s.Length<3||!Char.IsLetter(s[0])||s[1]!=':'||s[2]!='\\')throw new IOException("Укажите полный путь к локальной папке.");
 string dir=Path.GetFullPath(s).TrimEnd('\\');
 if(dir.Length==2)dir+="\\";
 if(!String.Equals(Path.GetFileName(dir),"Lepestok",StringComparison.OrdinalIgnoreCase))dir=Path.Combine(dir,"Lepestok");
 if(dir.Length>210)throw new IOException("Выберите более короткий путь.");
 return dir;
 }
 static bool Modern(){
 int b;return int.TryParse(Convert.ToString(Registry.GetValue(@"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion","CurrentBuildNumber","0")),out b)&&b>=22621;
 }
 static string Dll(string dir){return Path.Combine(dir,"LepestokMenu.dll");}
 static bool Package(string dir,bool add,bool elevate){
 string command="$ErrorActionPreference='Stop'; ";
 if(add){
 // Paths are transported as data only.
 string data=Convert.ToBase64String(System.Text.Encoding.Unicode.GetBytes(dir));
 command+="$d=[Text.Encoding]::Unicode.GetString([Convert]::FromBase64String('"+data+"')); Add-AppxPackage -Path ([IO.Path]::Combine($d,'LepestokMenu.msix')) -ExternalLocation $d -AllowUnsigned -ForceUpdateFromAnyVersion; if(!(Get-AppxPackage -Name Lepestok.DesktopMenu)){exit 2}";
 }else command+="Get-AppxPackage -Name Lepestok.DesktopMenu | Remove-AppxPackage";
 var info=new ProcessStartInfo(Path.Combine(Environment.SystemDirectory,@"WindowsPowerShell\v1.0\powershell.exe"),"-NoLogo -NoProfile -NonInteractive -Command "+Quote(command));
 info.UseShellExecute=elevate;info.WindowStyle=ProcessWindowStyle.Hidden;info.CreateNoWindow=true;
 if(elevate)info.Verb="runas";
 try{using(var ps=Process.Start(info)){ps.WaitForExit();return ps.ExitCode==0;}}catch(System.ComponentModel.Win32Exception){return false;}
 }
 static bool Register(string dir){
 if(!Modern())return false;
 string file=Path.Combine(dir,"LepestokMenu.msix");
 Extract(file,"package");
 try{
 if(Package(dir,true,false))return true;
 if(MessageBox.Show("Windows не зарегистрировала расширение меню без повышения прав. Разрешить повторную попытку с правами администратора? Пакет «Лепесток» не подписан. При отказе останется классическое меню.","Меню Windows 11",MessageBoxButtons.YesNo,MessageBoxIcon.Question)==DialogResult.Yes)return Package(dir,true,true);
 return false;
 }finally{File.Delete(file);}
 }
 static void Unregister(string dir){
 if(!File.Exists(Dll(dir)))return;
 if(Modern()&&!Package(dir,false,false))throw new IOException("Windows не смогла удалить расширение. Закройте меню Проводника и повторите попытку.");
 File.Delete(Dll(dir));
 }
 static void Shortcut(string folder,string dir,string old,bool remove){
 string location=Path.Combine(folder,"Лепесток.lnk");
 if(remove&&!File.Exists(location))return;
 dynamic shell=Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell"));
 dynamic link=shell.CreateShortcut(location);
 if(File.Exists(location)){
 string target=link.TargetPath;
 if(!String.Equals(target,App(dir),StringComparison.OrdinalIgnoreCase)&&(old==null||!String.Equals(target,App(old),StringComparison.OrdinalIgnoreCase)))return;
 }
 if(remove){File.Delete(location);return;}
 link.TargetPath=App(dir);link.Arguments="--launcher";link.WorkingDirectory=dir;link.Description="Открыть лаунчер заметок";link.IconLocation=App(dir)+",0";link.Save();
 }
 static void DesktopLink(string dir,string old,bool remove){
 try{Shortcut(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory),dir,old,remove);}
 catch(Exception err){MessageBox.Show("Не удалось обновить ярлык «Лепесток». Лаунчер доступен через значок в трее.\n"+err.Message);}
 }
 static void Remove(){
 string dir=current;if(String.IsNullOrEmpty(dir)){MessageBox.Show("Установка не найдена.","Лепесток");return;}
 if(MessageBox.Show("Удалить «Лепесток» из папки\n"+dir+"?\n\nТексты заметок останутся в папке данных.","Лепесток",MessageBoxButtons.YesNo,MessageBoxIcon.Question)!=DialogResult.Yes)return;
 StopApp(dir);
 Unregister(dir);
 DisableBadge();
 DesktopLink(dir,null,true);
 File.Delete(App(dir));
 using(var key=Registry.CurrentUser.OpenSubKey(Run,true))if(key!=null)key.DeleteValue("Lepestok",false);
 Registry.CurrentUser.DeleteSubKeyTree(MenuKey,false);
 foreach(string key in FileMenus)Registry.CurrentUser.DeleteSubKeyTree(key,false);
 Registry.CurrentUser.DeleteSubKeyTree(Un,false);
 Notify();
 // The uninstaller can only be removed once its process exits.
 string helper=Path.Combine(Path.GetTempPath(),Guid.NewGuid().ToString("N")+".exe");
 File.Copy(Application.ExecutablePath,helper);
 Process.Start(new ProcessStartInfo(helper,"--cleanup "+Process.GetCurrentProcess().Id+" "+Quote(dir)){WorkingDirectory=Path.GetTempPath(),UseShellExecute=false});
 }
 static void Cleanup(string[] args){
 try{using(var p=Process.GetProcessById(int.Parse(args[1])))p.WaitForExit(10000);}catch(ArgumentException){}
 string dir=Path.GetFullPath(args[2]);
 string file=Remover(dir);
 if(File.Exists(file)&&Convert.ToBase64String(File.ReadAllBytes(file))==Convert.ToBase64String(File.ReadAllBytes(Application.ExecutablePath))){
 File.Delete(file);
 if(String.Equals(new DirectoryInfo(dir).Name,"Lepestok",StringComparison.OrdinalIgnoreCase)&&Directory.GetFileSystemEntries(dir).Length==0){
 try{Directory.Delete(dir,false);}catch(IOException){}
 }
 }
 }
 static void Extract(string dest,string resource="app"){
 using(var src=Assembly.GetExecutingAssembly().GetManifestResourceStream(resource))
 using(var f=new FileStream(dest,FileMode.CreateNew,FileAccess.Write))src.CopyTo(f);
 }
 void Install(object sender,EventArgs e){
 install.Enabled=false;
 try{
 string dir=Destination(path.Text);
 string previous=current;
 bool update=previous!=null;
 bool same=update&&String.Equals(dir,previous,StringComparison.OrdinalIgnoreCase); Directory.CreateDirectory(dir);
 string exe=App(dir),rem=Remover(dir);
 if(File.Exists(Path.Combine(dir,"LepestokMenu.msix"))||(!same&&(File.Exists(exe)||File.Exists(rem)||File.Exists(Dll(dir)))))throw new IOException("В папке уже есть файлы с такими именами. Выберите другую папку.");
 string tmp=Path.Combine(dir,Guid.NewGuid().ToString("N")+".tmp");
 try{
 Extract(tmp);
 if(update){StopApp(previous);Unregister(previous);}
 File.Copy(Application.ExecutablePath,rem,same);
 if(same&&File.Exists(exe))File.Replace(tmp,exe,null);else File.Move(tmp,exe);
 }finally{if(File.Exists(tmp))File.Delete(tmp);}
 Extract(Dll(dir),"menu");
 Set(Un,"DisplayName","Лепесток — заметки на рабочем столе");
 Set(Un,"InstallLocation",dir);Set(Un,"DisplayVersion","2.1.3");
 Set(Un,"UninstallString",Quote(rem)+" --remove");Set(Un,"DisplayIcon",exe);
 Set(Un,"NoModify",1);Set(Un,"NoRepair",1);
 foreach(string key in FileMenus){
 Set(key,"MUIVerb","Лепесток — заметка…");Set(key,"Icon",Quote(exe)+",0");Set(key,"MultiSelectModel","Single");
 Set(key+@"\command","",Quote(exe)+" --file "+Quote("%1"));
 }
 bool modern=Register(dir);
 if(modern)Registry.CurrentUser.DeleteSubKeyTree(MenuKey,false);
 else{
 Set(MenuKey,"MUIVerb","Создать заметку");Set(MenuKey,"Icon",Quote(exe)+",0");
 Set(MenuKey+@"\command","",Quote(exe)+" --new");
 }
 using(var key=Registry.CurrentUser.CreateSubKey(Run)){
 if(startup.Checked)key.SetValue("Lepestok",Quote(exe)+" --restore");else key.DeleteValue("Lepestok",false);
 }
 Notify();
 if(update&&!same){
 try{File.Delete(App(previous));File.Delete(Remover(previous));}
 catch(IOException){MessageBox.Show("Предыдущие файлы заняты. Новая версия установлена в "+dir);}
 catch(UnauthorizedAccessException){MessageBox.Show("Не удалось убрать старые файлы из "+previous);}
 }
 string badgeResult=ConfigureBadge(dir,badges.Checked);Notify();
 DesktopLink(dir,previous,false);
 if(launch.Checked)Process.Start(exe,update?"--launcher":"--welcome --new");
 MessageBox.Show((modern?"Установка завершена. Меню Windows 11 зарегистрировано.":"Приложение установлено. «Создать заметку» доступно в классическом меню.")+"\n\n"+badgeResult,"Лепесток");
 if(tutorial.Checked){using(var tour=new Tour())tour.ShowDialog(this);}
 Close();
 }catch(Exception err){MessageBox.Show(err.Message,"Установка не завершена",MessageBoxButtons.OK,MessageBoxIcon.Warning);}
 finally{install.Enabled=true;}
 }
 T Add<T>(T c,string text,int x,int y,int w,int h) where T:Control{
 c.Text=text;c.SetBounds(x,y,w,h);Controls.Add(c);return c;
 }
 Setup(){
 Text="Установка  ·  Лепесток";Font=new Font("Segoe UI",10);Mist.Style(this);DoubleBuffered=true;
 AutoScaleMode=AutoScaleMode.None;ClientSize=new Size(570,475);FormBorderStyle=FormBorderStyle.FixedDialog;MaximizeBox=false;StartPosition=FormStartPosition.CenterScreen;
 var top=Add(new Label(),"Лепесток",0,0,570,84);
 top.Paint+=delegate(object o,PaintEventArgs e){var g=e.Graphics;g.Clear(Mist.Base);var k=top.Width/570f;g.ScaleTransform(k,k);g.SmoothingMode=System.Drawing.Drawing2D.SmoothingMode.AntiAlias;
 using(var shape=Mist.Round(12,9,546,72,19))
 using(var brush=new System.Drawing.Drawing2D.LinearGradientBrush(new Rectangle(12,9,546,72),Color.FromArgb(70,65,86),Color.FromArgb(46,57,72),10f))
 using(var edge=new Pen(Color.FromArgb(75,230,224,255))){g.FillPath(brush,shape);g.DrawPath(edge,shape);}
 using(var mark=Mist.Round(31,29,32,32,9))using(var lilac=new SolidBrush(Mist.Lilac))using(var pen=new Pen(Mist.Base,2)){g.FillPath(lilac,mark);g.DrawLine(pen,39,40,55,40);g.DrawLine(pen,39,47,50,47);}
 using(var title=new Font("Segoe UI Semibold",28,GraphicsUnit.Pixel))using(var txt=new SolidBrush(Mist.Ink))g.DrawString("Лепесток",title,txt,74,24);
 using(var ver=new Font("Segoe UI",14,GraphicsUnit.Pixel))using(var sub=new SolidBrush(Mist.Soft))g.DrawString("Версия 2.1.3",ver,sub,440,34);};
 Add(new Label(),"Стикеры на рабочем столе  ·  Только для текущего пользователя",28,99,530,28);
 Add(new Label(),"Папка установки",28,141,490,24).Font=new Font(Font,FontStyle.Bold);
 Add(path,current??Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),@"Programs"),30,172,400,30);
 Add(new Button(),"Обзор…",440,169,100,32).Click+=delegate{
 using(var f=new FolderBrowserDialog()){f.Description="Выберите папку установки «Лепестка»";f.SelectedPath=path.Text;if(f.ShowDialog()==DialogResult.OK)path.Text=f.SelectedPath;}
 };
 var preview=Add(new Label(),"",30,206,510,37);
 preview.AutoEllipsis=true;preview.UseMnemonic=false;preview.Font=new Font("Segoe UI",9);
 path.TextChanged+=delegate{try{preview.Text="Будет установлено в "+Destination(path.Text);}catch{preview.Text="Укажите полный путь к папке.";}}; 
 try{preview.Text="Будет установлено в "+Destination(path.Text);}catch{}
 Add(startup,"Восстанавливать заметки при входе в Windows",30,252,500,28).Checked=true;
 Add(launch,current==null?"Открыть лаунчер и создать первый стикер":"Открыть лаунчер после обновления",30,283,500,28).Checked=true;
 Add(tutorial,"Показать анимированное обучение после установки",30,312,515,28).Checked=true;
 Add(badges,"Дополнительные системные метки (права администратора)",30,345,530,43).Checked=true;
 Add(install,current==null?"Установить":"Обновить",373,402,167,46).Click+=Install;install.FlatStyle=FlatStyle.Flat;install.BackColor=ForeColor;install.ForeColor=Color.White;
 Add(new Button(),"Обучение  ▶",30,402,202,46).Click+=delegate{using(var tour=new Tour())tour.ShowDialog(this);};
 Add(new Button(),"Отмена",246,402,115,46).Click+=delegate{Close();};
 path.BackColor=Mist.Panel;path.ForeColor=Mist.Ink;path.BorderStyle=BorderStyle.FixedSingle;preview.ForeColor=Mist.Soft;
 foreach(Control c in Controls){if(c is Button)Mist.Button((Button)c,c==install);if(c is CheckBox)Mist.Toggle((CheckBox)c);}
 AcceptButton=install;
 using(var g=CreateGraphics())Scale(new SizeF(g.DpiX/96f,g.DpiY/96f));
 }
 [STAThread] static void Main(string[] args){
 Application.EnableVisualStyles();
 try{
 if(args.Length==1&&(args[0]=="--register-badge"||args[0]=="--unregister-badge")){MachineBadge(args[0]=="--register-badge");return;}
 if(args.Length==1&&args[0]=="--updates"){Application.Run(new Updates());return;}
 if(args.Length==1&&args[0]=="--check-feed"){Updates.CheckFeed();return;}
 if(args.Length==1&&args[0]=="--guide"){Application.Run(new Tour());return;}
 if(args.Length==1&&args[0]=="--cleanup"){return;}
 if(args.Length==3&&args[0]=="--cleanup"){Cleanup(args);return;}
 if((args.Length==1&&args[0]=="--remove")||(args.Length==0&&String.Equals(Path.GetFileName(Application.ExecutablePath),"Lepestok.Uninstall.exe",StringComparison.OrdinalIgnoreCase))){Remove();return;}
 if(args.Length==1&&args[0]=="--verify"){Updates.Verify();using(var f=new Setup()){if(f.path.Text.Length==0)throw new Exception();f.path.Text=@"D:\Программы";Mist.Verify(f,"setup.png");Extract("check-app.exe");Extract("check-menu.dll","menu");Extract("check-overlay.dll","overlay");if(!SameBadge("check-overlay.dll"))throw new Exception("Ошибка библиотеки меток");Extract("check-package.msix","package");using(var tour=new Tour())tour.Verify("tour-check");string verifyDir=Path.GetFullPath("tour-check");Shortcut(verifyDir,verifyDir,null,false);if(!File.Exists(Path.Combine(verifyDir,"Лепесток.lnk")))throw new Exception("Проверка ярлыка");Shortcut(verifyDir,verifyDir,null,true);if(File.Exists(Path.Combine(verifyDir,"Лепесток.lnk")))throw new Exception("Проверка удаления ярлыка");}return;}
 Application.Run(new Setup());
 }catch(Exception ex){if(args.Length==1 && (args[0]=="--verify"||args[0]=="--check-feed"))File.WriteAllText("verification-error.txt",ex.ToString());else MessageBox.Show(ex.Message,"Лепесток");Environment.ExitCode=1;}
 }
}


