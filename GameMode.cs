using System;
using System.IO;
using System.Threading;
using System.Diagnostics;
using System.Reflection;
using System.Security.Principal;
using System.Windows.Forms;
using System.Security.Cryptography;
using System.Runtime.InteropServices;

[assembly: AssemblyTitle("SpyxFiles Game Mode")]
[assembly: AssemblyProduct("SpyxFiles")]
[assembly: AssemblyVersion("1.3.16.0")]

internal static class GameMode {
    static readonly string Sid = WindowsIdentity.GetCurrent().User.Value;
    static readonly string TaskName = "SpyxFiles Game Mode " + Sid;
    static readonly string Home = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), "SpyxFiles Game Mode " + Sid);
    static readonly string Agent = Path.Combine(Home, "SpyxGameMode.exe");
    static readonly string Tap = Path.Combine(Home, "spyx-game-tap.exe");
    static readonly string Self = Assembly.GetExecutingAssembly().Location;
    static readonly string App = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), @"Programs\SpyxFiles\current\spyxfiles.exe");
    static readonly int Session = Process.GetCurrentProcess().SessionId;
    static bool Admin { get { return new WindowsPrincipal(WindowsIdentity.GetCurrent()).IsInRole(WindowsBuiltInRole.Administrator); } }
    static void Notice(string text) { MessageBox.Show(text, "SpyxFiles Game Mode", MessageBoxButtons.OK, MessageBoxIcon.Information); }
    static bool Confirm(string text) { return MessageBox.Show(text, "SpyxFiles Game Mode", MessageBoxButtons.YesNo, MessageBoxIcon.Question) == DialogResult.Yes; }
    static dynamic Scheduler() {
        dynamic service = Activator.CreateInstance(Type.GetTypeFromProgID("Schedule.Service", true));
        service.Connect();
        return service;
    }
    static dynamic TaskFor(dynamic folder) {
        try { return folder.GetTask(TaskName); }
        catch (FileNotFoundException) { return null; }
    }
    static void CheckHome() {
        if (!Admin) throw new UnauthorizedAccessException();
        if (Directory.Exists(Home) && (File.GetAttributes(Home) & FileAttributes.ReparsePoint) != 0)
            throw new InvalidDataException("Unexpected Game Mode folder.");
    }
    static void Extract() {
        using (Stream input = Assembly.GetExecutingAssembly().GetManifestResourceStream("tap"))
        using (FileStream output = new FileStream(Tap, FileMode.CreateNew, FileAccess.Write))
            input.CopyTo(output);
    }
    static void Install() {
        CheckHome();
        dynamic service = Scheduler();
        dynamic folder = service.GetFolder(@"\");
        if (Directory.Exists(Home) || TaskFor(folder) != null)
            throw new InvalidOperationException("Game Mode already exists. Remove it before reinstalling.");
        Directory.CreateDirectory(Home);
        bool registered = false;
        try {
            File.Copy(Self, Agent, false);
            Extract();
            dynamic def = service.NewTask(0);
            def.RegistrationInfo.Description = "SpyxFiles Windows key support for Marvel Rivals while the Dock is enabled.";
            def.Principal.UserId = Sid;
            def.Principal.LogonType = 3;
            def.Principal.RunLevel = 1;
            def.Settings.ExecutionTimeLimit = "PT0S";
            def.Settings.DisallowStartIfOnBatteries = false;
            def.Settings.StopIfGoingOnBatteries = false;
            def.Settings.MultipleInstances = 2;
            dynamic login = def.Triggers.Create(9);
            login.UserId = Sid;
            dynamic action = def.Actions.Create(0);
            action.Path = Agent;
            action.WorkingDirectory = Home;
            action.Arguments = "--watch";
            dynamic task = folder.RegisterTaskDefinition(TaskName, def, 2, Sid, null, 3);
            registered = true;
            task.Run(null);
            for (int i=0;i<40;i++) {
                Thread.Sleep(250);
                if (task.State == 4) return;
            }
            throw new InvalidOperationException("Windows could not start Game Mode.");
        } catch {
            if (registered) Remove();
            else { File.Delete(Tap); File.Delete(Agent); Directory.Delete(Home); }
            throw;
        }
    }
    static void Remove() {
        CheckHome();
        dynamic folder = Scheduler().GetFolder(@"\");
        dynamic task = TaskFor(folder);
        if (task != null) {
            if (!String.Equals((string)task.Definition.Actions.Item(1).Path,Agent,StringComparison.OrdinalIgnoreCase))
                throw new InvalidDataException("Unexpected Game Mode task.");
            task.Stop(0);
            folder.DeleteTask(TaskName,0);
        }
        if (!Directory.Exists(Home)) return;
        for (int n=0;;n++) {
            try { File.Delete(Tap); File.Delete(Agent); Directory.Delete(Home); return; }
            catch (IOException) { if(n>=40) throw; Thread.Sleep(250); }
            catch (UnauthorizedAccessException) { if(n>=40) throw; Thread.Sleep(250); }
        }
    }
    static int Find(string name, bool dock) {
        int found=0;
        foreach (Process p in Process.GetProcessesByName(name)) {
            using(p) try {
                if (p.SessionId != Session) continue;
                if (dock) {
                    if (!String.Equals(p.MainModule.FileName,App,StringComparison.OrdinalIgnoreCase)) continue;
                    Semaphore signal;
                    if (!Semaphore.TryOpenExisting(@"Local\SpyxFiles-GameStart-" + p.Id, System.Security.AccessControl.SemaphoreRights.Modify, out signal)) continue;
                    signal.Dispose();
                }
                if (found != 0) return -1;
                found=p.Id;
            } catch (InvalidOperationException) {} catch (System.ComponentModel.Win32Exception) {} catch (UnauthorizedAccessException) {}
        }
        return found;
    }
    static void Watch() {
        CheckHome();
        if (!String.Equals(Self,Agent,StringComparison.OrdinalIgnoreCase)) throw new UnauthorizedAccessException();
        while (true) {
            int game=Find("Marvel-Win64-Shipping",false);
            if (game>0 && Find("spyx-game-tap",false)==0) {
                int dock=Find("spyxfiles",true);
                if(dock>0) {
                    var info=new ProcessStartInfo(Tap, dock+" "+game){UseShellExecute=false, WorkingDirectory=Home, CreateNoWindow=true};
                    using(Process p=Process.Start(info)) {
                        p.WaitForExit();
                        if(p.ExitCode!=0) Thread.Sleep(10000);
                    }
                }
            }
            Thread.Sleep(2000);
        }
    }
    static int Elevate(string action) {
        var info=new ProcessStartInfo(Self, action+" "+Sid){UseShellExecute=true,Verb="runas",WorkingDirectory=Environment.SystemDirectory};
        using(Process p=Process.Start(info)){p.WaitForExit();return p.ExitCode;}
    }
    [STAThread]
    static int Main(string[] args) {
        try {
            if (args.Length == 2 && args[1]==Sid && Admin) {
                if (args[0]=="--install") { Install(); return 0; }
                if (args[0]=="--remove") { Remove(); return 0; }
            }
            if (args.Length != 1) return 2;
            if (args[0]=="--watch") { Watch(); return 0; }
            if (args[0]=="--check") {
                using(var data=Assembly.GetExecutingAssembly().GetManifestResourceStream("tap"))
                using(var sha=SHA256.Create())
                    return BitConverter.ToString(sha.ComputeHash(data)).Replace("-","")=="@HASH@" ? 0 : 1;
            }
            bool installed=Directory.Exists(Home);
            if (args[0]=="--uninstall") return installed ? Elevate("--remove") : 0;
            if (args[0]!="--configure") return 2;
            if (installed && !Confirm("Automatic Game Mode is installed. Remove the sign-in task and game helper?")) return 0;
            if (!installed && !Confirm("Install automatic Game Mode for this account? The helper starts at sign-in and handles the Windows key only for Marvel Rivals with the Dock enabled. Windows will ask for administrator approval.")) return 0;
            int code=Elevate(installed?"--remove":"--install");
            if (code==0) Notice(installed?"Automatic Game Mode removed.":"Game Mode is ready. Keep the SpyxFiles Dock enabled when playing Marvel Rivals.");
            else Notice("Windows could not change Game Mode. Use your own administrator account.");
            return code;
        } catch(Exception e) {
            if(args.Length==0 || args[0]!="--watch") Notice(e.Message);
            return 1;
        }
    }
}
