using System;
using System.IO;
using System.Drawing;
using System.Diagnostics;
using System.Net;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using System.Web.Script.Serialization;
using System.Windows.Forms;

sealed class Updates : Form {
    const string Repo = "stmalih/Lepestok";
    const string Latest = "https://api.github.com/repos/"+Repo+"/releases/latest";
    const string Releases = "https://github.com/"+Repo+"/releases";
    public class Release {
        public string tag_name {get;set;}
        public bool prerelease {get;set;}
        public bool draft {get;set;}
        public Asset[] assets {get;set;}
    }
    public class Asset {
        public string name {get;set;}
        public string digest {get;set;}
        public string browser_download_url {get;set;}
        public long size {get;set;}
    }
    static byte[] Fetch(string url,long limit) {
        ServicePointManager.SecurityProtocol=SecurityProtocolType.Tls12;
        for(int i=0;i<4;i++){
            var uri=new Uri(url);
            if(uri.Scheme!="https" || !uri.IsDefaultPort || uri.UserInfo!="" ||
                (uri.Host!="api.github.com" && uri.Host!="github.com" && uri.Host!="release-assets.githubusercontent.com" && uri.Host!="objects.githubusercontent.com"))
                throw new InvalidDataException("Недопустимый адрес загрузки.");
            var req=(HttpWebRequest)WebRequest.Create(uri);
            req.UserAgent="Lepestok/"+Setup.VersionText;
            req.Timeout=20000;
            req.ReadWriteTimeout=20000;
            req.AllowAutoRedirect=false;
            using(var res=(HttpWebResponse)req.GetResponse()){
                if((int)res.StatusCode>=300 && (int)res.StatusCode<400){
                    url=new Uri(uri,res.Headers["Location"]).AbsoluteUri;
                    continue;
                }
                if(res.StatusCode!=HttpStatusCode.OK || res.ContentLength>limit)throw new InvalidDataException("Некорректный ответ GitHub.");
                using(var input=res.GetResponseStream())
                using(var output=new MemoryStream()){
                    var buf=new byte[65536];
                    int n;
                    while((n=input.Read(buf,0,buf.Length))>0){
                        if(output.Length+n>limit)throw new InvalidDataException("Слишком большой файл.");
                        output.Write(buf,0,n);
                    }
                    return output.ToArray();
                }
            }
        }
        throw new InvalidDataException("Слишком много перенаправлений.");
    }
    static Version Number(Release r){
        if(r==null || r.draft || r.prerelease || !Regex.IsMatch(r.tag_name??"", @"\Av[0-9]+\.[0-9]+\.[0-9]+\z"))
            throw new InvalidDataException("Некорректный номер релиза.");
        return new Version(r.tag_name.Substring(1));
    }
    static Asset Installer(Release r){
        string name="Lepestok-Setup-"+Number(r)+".exe";
        foreach(var a in r.assets??new Asset[0]){
            if(a.name==name && a.browser_download_url==Releases+"/download/"+r.tag_name+"/"+name &&
                a.size>0 && a.size<=64*1024*1024 && Regex.IsMatch(a.digest??"", @"\Asha256:[a-f0-9]{64}\z"))return a;
        }
        throw new InvalidDataException("В релизе ещё нет установщика с контрольной суммой.");
    }
    static Release LatestRelease(){
        return new JavaScriptSerializer().Deserialize<Release>(Encoding.UTF8.GetString(Fetch(Latest,1024*1024)));
    }
    static bool Valid(Asset a,byte[] content){
        using(var sha=SHA256.Create()){
            return a.size==content.Length && a.digest=="sha256:"+BitConverter.ToString(sha.ComputeHash(content)).Replace("-","").ToLowerInvariant();
        }
    }
    static byte[] Download(Asset a){
        var bytes=Fetch(a.browser_download_url,a.size);
        if(!Valid(a,bytes))throw new InvalidDataException("Контрольная сумма не совпала. Установка отменена.");
        return bytes;
    }
    public static void Verify(){
        var r=new Release{tag_name="v2.10.0"};
        var a=new Asset{name="Lepestok-Setup-2.10.0.exe",size=3,digest="sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"};
        a.browser_download_url=Releases+"/download/v2.10.0/"+a.name;
        r.assets=new[]{a};
        if(Number(r)<=new Version("2.9.9") || !Valid(Installer(r),Encoding.ASCII.GetBytes("abc")) || Valid(a,Encoding.ASCII.GetBytes("abd"))) throw new Exception("Update verification failed");
        a.browser_download_url="https://example.org/"+a.name;
        try{Installer(r);throw new Exception("Unexpected host accepted");}catch(InvalidDataException){}
        r.prerelease=true;
        try{Number(r);throw new Exception("Preview accepted");}catch(InvalidDataException){}
    }
    public static void CheckFeed(){
        var r=LatestRelease();
        var a=Installer(r);
        Download(a);
        File.WriteAllText("feed-check.txt",r.tag_name+" "+a.digest);
    }
    Label status=new Label();
    Button action=new Button();
    Asset next;
    public Updates(){
        Text="Лепесток · Обновления";
        Font=new Font("Segoe UI",10);
        Mist.Style(this);
        FormBorderStyle=FormBorderStyle.FixedDialog;
        MaximizeBox=false;
        StartPosition=FormStartPosition.CenterScreen;
        ClientSize=new Size(460,220);
        Controls.Add(new Label{Text="Лепесток   "+Setup.VersionText,Font=new Font("Segoe UI",16,FontStyle.Bold),Bounds=new Rectangle(22,18,415,40)});
        status.Bounds=new Rectangle(24,66,417,82);
        Controls.Add(status);
        var link=new Button{Text="Релизы GitHub",Bounds=new Rectangle(22,159,153,40)};
        link.Click+=delegate{Process.Start(Releases);};
        Mist.Button(link,false);
        Controls.Add(link);
        action.Bounds=new Rectangle(186,159,252,40);
        Mist.Button(action,true);
        Controls.Add(action);
        action.Click+=delegate{Run();};
        Shown+=delegate{Run();};
    }
    async void Run(){
        action.Enabled=false;
        try{
            if(next==null){
                status.Text="Проверяем стабильные релизы на GitHub…";
                action.Text="Проверяем…";
                var r=await Task.Run(()=>LatestRelease());
                if(IsDisposed)return;
                if(Number(r)<=new Version(Setup.VersionText)){
                    status.Text="У вас актуальная версия. Новых обновлений нет.";
                    action.Text="Проверить ещё раз";
                    return;
                }
                next=Installer(r);
                status.Text="Доступна версия "+Number(r)+". После проверки файла откроется установщик. Для установки нажмите «Обновить».";
                action.Text="Скачать и открыть "+Number(r);
            }else{
                status.Text="Скачиваем установщик и проверяем SHA-256…";
                action.Text="Загрузка…";
                var bytes=await Task.Run(()=>Download(next));
                if(IsDisposed)return;
                string dir=Directory.CreateDirectory(Path.Combine(Path.GetTempPath(),"Lepestok-"+Guid.NewGuid().ToString("N"))).FullName;
                string file=Path.Combine(dir,next.name);
                using(var output=new FileStream(file,FileMode.CreateNew,FileAccess.Write,FileShare.None))output.Write(bytes,0,bytes.Length);
                if(!WriteZone(file))throw new IOException("Не удалось сохранить метку загрузки Windows.");
                using(var guard=File.Open(file,FileMode.Open,FileAccess.Read,FileShare.Read)){
                    if(!Valid(next,File.ReadAllBytes(file)))throw new InvalidDataException("Файл изменился.");
                    Process.Start(new ProcessStartInfo(file){UseShellExecute=true,WorkingDirectory=dir});
                }
                Close();
            }
        }catch(Exception ex){
            if(IsDisposed)return;
            next=null;
            status.Text=ex is InvalidDataException ? ex.Message : "Не удалось обновить приложение. Проверьте подключение или откройте релизы GitHub.";
            action.Text="Повторить";
        }finally{if(!IsDisposed)action.Enabled=true;}
    }
    [System.Runtime.InteropServices.DllImport("kernel32.dll",CharSet=System.Runtime.InteropServices.CharSet.Unicode)]
    static extern Microsoft.Win32.SafeHandles.SafeFileHandle CreateFile(string path,uint access,uint share,IntPtr security,uint creation,uint flags,IntPtr template);
    static bool WriteZone(string path){
        using(var h=CreateFile(path+":Zone.Identifier",0x40000000,0,IntPtr.Zero,2,0,IntPtr.Zero)){
            if(h.IsInvalid)return false;
            using(var stream=new FileStream(h,FileAccess.Write)){
                var marker=Encoding.ASCII.GetBytes("[ZoneTransfer]\r\nZoneId=3\r\n");
                stream.Write(marker,0,marker.Length);
            }
            return true;
        }
    }
}
