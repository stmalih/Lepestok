using System;
using System.IO;
using System.Reflection;
using System.Diagnostics;
using System.Windows.Forms;
using Microsoft.Win32;

partial class Setup {
 const string BadgeId="{24B7A09C-7D2F-445B-9782-EE6929B18107}";
 const string BadgeClass=@"Software\Classes\CLSID\"+BadgeId;
 const string BadgeList=@"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\ShellIconOverlayIdentifiers\Lepestok";
 const string BadgeName="LepestokOverlay-2.1.1.dll";
 CheckBox badges=new CheckBox();
 static bool HasBadge(){
 using(var key=Registry.LocalMachine.OpenSubKey(BadgeList))return key!=null&&String.Equals(key.GetValue("") as string,BadgeId,StringComparison.OrdinalIgnoreCase);
 }
 // The elevated operation only changes the fixed Explorer identifier. It accepts no paths.
 // The COM server path is scoped to the installing account.
 static void MachineBadge(bool add){
 using(var k=Registry.LocalMachine.OpenSubKey(BadgeList)){
 if(k!=null&&!String.Equals(k.GetValue("") as string,BadgeId,StringComparison.OrdinalIgnoreCase))
 throw new IOException("Имя обработчика меток уже занято.");
 }
 if(add){using(var k=Registry.LocalMachine.CreateSubKey(BadgeList))k.SetValue("",BadgeId);}
 else if(HasBadge())Registry.LocalMachine.DeleteSubKey(BadgeList,false);
 }
 static bool ChangeBadge(bool add){
 if(HasBadge()==add)return true;
 var info=new ProcessStartInfo(Application.ExecutablePath,add?"--register-badge":"--unregister-badge");
 info.UseShellExecute=true;info.Verb="runas";
 try{using(var ps=Process.Start(info)){ps.WaitForExit();return ps.ExitCode==0&&HasBadge()==add;}}
 catch(System.ComponentModel.Win32Exception){return false;}
 }
 static bool SameBadge(string file){
 using(var src=Assembly.GetExecutingAssembly().GetManifestResourceStream("overlay"))
 using(var disk=File.OpenRead(file)){
 if(src.Length!=disk.Length)return false;
 using(var hash=System.Security.Cryptography.SHA256.Create()){
 return Convert.ToBase64String(hash.ComputeHash(src))==Convert.ToBase64String(hash.ComputeHash(disk));
 }}
 }
 static string BadgePath(){
 using(var key=Registry.CurrentUser.OpenSubKey(BadgeClass+@"\InprocServer32"))return key==null?null:key.GetValue("") as string;
 }
 static void CleanBadge(string file){
 if(String.IsNullOrEmpty(file)||!File.Exists(file)||!String.Equals(Path.GetFileName(file),BadgeName,StringComparison.OrdinalIgnoreCase))return;
 try{if(SameBadge(file))File.Delete(file);}
 catch(IOException){MessageBox.Show("Проводник ещё использует библиотеку меток. После выхода из Windows её можно удалить из папки приложения.","Лепесток");}
 }
 static void DisableBadge(){
 string old=BadgePath();if(old==null)return;
 Registry.CurrentUser.DeleteSubKeyTree(BadgeClass,false);
 if(!ChangeBadge(false))MessageBox.Show("Метки отключены для этой учётной записи. Системная запись обработчика осталась, поскольку удаление не подтверждено.","Лепесток");
 CleanBadge(old);
 }
 static string ConfigureBadge(string dir,bool enable){
 try{
 if(!enable){DisableBadge();return "Метки видны при работающем Лепестке.";}
 var file=Path.Combine(dir,BadgeName);
 var old=BadgePath();
 bool fresh=!File.Exists(file);
 if(!fresh&&!SameBadge(file))throw new IOException("В папке уже есть другая библиотека с именем "+BadgeName);
 if(fresh)Extract(file,"overlay");
 if(!ChangeBadge(true)){
 if(fresh)CleanBadge(file);
 return "Системное расширение не зарегистрировано. Метки доступны при работающем Лепестке.";
 }
 Set(BadgeClass,"","Лепесток — метки файлов");
 Set(BadgeClass+@"\InprocServer32","ThreadingModel","Apartment");
 Set(BadgeClass+@"\InprocServer32","",file);
 if(!String.Equals(old,file,StringComparison.OrdinalIgnoreCase))CleanBadge(old);
 return "Метки доступны при работающем Лепестке. Системное расширение загрузится при следующем входе в Windows.";
 }catch(Exception e){return "Не удалось настроить метки Проводника. "+e.Message;}
 }
}
