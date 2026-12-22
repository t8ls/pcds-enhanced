using System;
using System.IO;
using System.Net;
using System.Net.Sockets;
using System.Linq;
using System.Diagnostics;
using System.Drawing;
using System.Text;
using System.Text.RegularExpressions;
using System.Security.Cryptography;
using System.Threading.Tasks;
using System.Windows.Forms;
using System.Collections.Generic;
using System.Web.Script.Serialization;

static class Program {
 [STAThread] static int Main(string[] args) {
  Application.EnableVisualStyles(); Application.SetCompatibleTextRenderingDefault(false);
  try {
   using (var app = new Launcher()) {
    if (args.Length == 1 && args[0] == "--self-test") { app.CreateControl(); return app.Controls.Count > 0 ? 0 : 1; }
    Application.Run(app);
   }
   return 0;
  } catch(Exception e) { if (args.Length == 0) MessageBox.Show(e.Message,"PCDS Enhanced"); return 1; }
 }
}
sealed class Launcher : Form {
 const string Fingerprint = "4ebc5a11f68e91db";
 const string TablesFormat = "8";
 const string SteamApiSha = "eb17909a76668cf9ae0b92a618a34a50f6c73d3a6787cb4dd8ce36a8b10bfb75";
 readonly string package = AppDomain.CurrentDomain.BaseDirectory;
 readonly TextBox game = new TextBox(), state = new TextBox(), log = new TextBox(), code = new TextBox();
 readonly CheckBox steam = new CheckBox { Text = "Steam-Koop aktivieren", AutoSize = true, Checked = true };
 readonly Button start = new Button { Text = "Starten", AutoSize = true }, stop = new Button { Text = "Speichern und stoppen", AutoSize = true, Enabled = false }, save = new Button { Text = "Jetzt speichern", AutoSize = true, Enabled = false }, import = new Button { Text = "JSON als Kopie übernehmen", AutoSize = true };
 readonly Label status = new Label { Text = "Bereit", AutoSize = true };
 readonly Label optionStatus=new Label{AutoSize=true}, loadedWorld=new Label{AutoSize=true}, selectedWorld=new Label{AutoSize=true};
 readonly Button applyOptions=new Button {Text="Übernehmen",AutoSize=true}, reloadOptions=new Button {Text="Für Datenordner laden",AutoSize=true}, useWorld=new Button{Text="Auswahl übernehmen",AutoSize=true};
 readonly ComboBox worldChoice=new ComboBox {DropDownStyle=ComboBoxStyle.DropDownList,Width=510};
 readonly CheckBox pause=new CheckBox{Text="Welt ohne Spieler pausieren",AutoSize=true}, advanced=new CheckBox{Text="Erweiterte Optionen anzeigen",AutoSize=true};
 readonly CheckBox[] dlcs=Array.ConvertAll(new[]{"Humble","Toxicity","Magnetaris"},s=>new CheckBox{Text=s,AutoSize=true});
 readonly NumericUpDown autosave=new NumericUpDown{Minimum=0,Maximum=1440,Width=86}, backups=new NumericUpDown{Minimum=0,Maximum=10000,Width=86}, backupEvery=new NumericUpDown{Minimum=0,Maximum=525600,Width=86}, maxPlayers=new NumericUpDown{Minimum=1,Maximum=100,Width=86};
 TableLayoutPanel editable; string loadedFolder,rulesSource,prefsSource,activeWorld; bool settingsReadable;
 FileStream worldSession;
 Process server; string token; int port; bool busy, stopping; int generation;
 public Launcher() {
  Text="PCDS Enhanced | Windows-Vorschau · 2.210"; StartPosition=FormStartPosition.CenterScreen;
  Font=new Font("Segoe UI",10); Size=new Size(850,600); MinimumSize=new Size(660,500);
  BackColor=Color.White; AutoScaleMode=AutoScaleMode.Font;
  game.Text=FindGame(); state.Text=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"PCDS-Enhanced","2.210");
  var tabs=new TabControl{Dock=DockStyle.Fill};
  Controls.Add(tabs); TableLayoutPanel layout, options, worlds;
  Page(tabs,"Übersicht",out layout); Page(tabs,"Server-Optionen",out options); Page(tabs,"Welt",out worlds);
  layout.RowCount=7;
  for(int i=0;i<6;i++)layout.RowStyles.Add(new RowStyle(SizeType.AutoSize));
  layout.RowStyles.Add(new RowStyle(SizeType.Percent,100));
  var title=new Label {Text="PCDS Enhanced", Font=new Font("Segoe UI",19,FontStyle.Bold), AutoSize=true, Margin=new Padding(3,3,3,5) };
  layout.Controls.Add(title);
  layout.Controls.Add(new Label {Text="Windows-Vorschau für The Planet Crafter 2.210 · Steam-Build 27444506",AutoSize=true,Margin=new Padding(3,1,3,12)});


  var actions=new FlowLayoutPanel {AutoSize=true,Dock=DockStyle.Fill,WrapContents=true,Margin=new Padding(0,8,0,4)};
  actions.Controls.AddRange(new Control[]{ start,save,stop }); layout.Controls.Add(actions);
  var join=new TableLayoutPanel {AutoSize=true,Dock=DockStyle.Fill,ColumnCount=3,Margin=new Padding(3,5,3,5)};
  join.ColumnStyles.Add(new ColumnStyle(SizeType.AutoSize)); join.ColumnStyles.Add(new ColumnStyle(SizeType.Percent,100)); join.ColumnStyles.Add(new ColumnStyle(SizeType.AutoSize));
  join.Controls.Add(new Label{Text="Steam-Joincode",AutoSize=true,Anchor=AnchorStyles.Left}); code.ReadOnly=true;code.Dock=DockStyle.Fill; join.Controls.Add(code);
  var copy=new Button {Text="Kopieren",AutoSize=true}; copy.Click+=(o,e)=>{ if(code.TextLength>0) Clipboard.SetText(code.Text); }; join.Controls.Add(copy); layout.Controls.Add(join);
  layout.Controls.Add(status); layout.Controls.Add(new Label { Text="Lokales Protokoll",AutoSize=true,Margin=new Padding(3,7,3,2) });
  log.Multiline=true; log.ReadOnly=true; log.ScrollBars=ScrollBars.Vertical; log.WordWrap=false; log.Dock=DockStyle.Fill;
  log.Font=new Font("Consolas",9); layout.Controls.Add(log);
  options.Controls.Add(new Label { Text="Diese Einstellungen gelten für alle Welten im gewählten Datenordner. Änderungen gelten ab dem nächsten Serverstart.", AutoSize=true,MaximumSize=new Size(700,0)});
  options.Controls.Add(PathRow("Steam-Spielordner",game));
  options.Controls.Add(PathRow("Spielstände & Daten",state));
  options.Controls.Add(reloadOptions);
  editable=new TableLayoutPanel{AutoSize=true,Dock=DockStyle.Fill,ColumnCount=1,Margin=new Padding(0,8,0,0)};
  editable.Controls.Add(steam); editable.Controls.Add(pause);
  editable.Controls.Add(Field("Automatisch speichern (Minuten)",autosave));
  editable.Controls.Add(new Label{Text="0: nur manuell oder beim Stoppen. Pausieren hält die Spielzeit an; der Server bleibt erreichbar.",AutoSize=true,MaximumSize=new Size(690,0)});
  editable.Controls.Add(advanced);
  var more=new TableLayoutPanel{AutoSize=true,Dock=DockStyle.Fill,ColumnCount=1,Visible=false};
  more.Controls.Add(Field("Spielerlimit",maxPlayers)); more.Controls.Add(Field("Backups behalten (0 = keine)",backups)); more.Controls.Add(Field("Backup-Abstand (Min., bei Speicherung)",backupEvery));
  var dlcRow=new FlowLayoutPanel{AutoSize=true,Dock=DockStyle.Fill}; dlcRow.Controls.Add(new Label {Text="Eigene DLCs (Steam-Besitz)",AutoSize=true}); dlcRow.Controls.AddRange(dlcs);
  more.Controls.Add(dlcRow); editable.Controls.Add(more);
  advanced.CheckedChanged+=(o,e)=>more.Visible=advanced.Checked;
  editable.Controls.Add(applyOptions);options.Controls.Add(editable);options.Controls.Add(optionStatus);
  worlds.Controls.Add(new Label {Text="Eine Welt pro Server. Beim Wechsel wird keine Welt überschrieben.",AutoSize=true});
  worlds.Controls.Add(loadedWorld); worlds.Controls.Add(selectedWorld);
  worlds.Controls.Add(worldChoice);worlds.Controls.Add(useWorld);worlds.Controls.Add(import);
  worlds.Controls.Add(new Label{Text="world.json ist die Standardwelt. Eine importierte Welt wird als getrennte Kopie verwaltet.",AutoSize=true,MaximumSize=new Size(690,0)});
  worldChoice.SelectedIndexChanged+=(o,e)=>UpdateWorldLabel();
  state.TextChanged+=(o,e)=>{loadedFolder=null;settingsReadable=false;optionStatus.Text="Datenordner geändert. Bitte Optionen für den neuen Ordner laden.";Toggle();};
  reloadOptions.Click+=(o,e)=>ReloadOptions();applyOptions.Click+=(o,e)=>ApplyOptions();
  useWorld.Click+=(o,e)=>{if(!Idle||!settingsReadable)return; try{
    string folder=DataFolder(),rel=SelectedRelative();ManagedWorld(folder,rel);Directory.CreateDirectory(folder);
    using(LockFolder(folder))SetWorldChoice(folder,rel);
    selectedWorld.Text="Nächster Start: "+rel+" (gespeichert)";
   }catch(Exception ex){Error(ex);}};
  tabs.SelectedIndexChanged+=(o,e)=>{if(Idle && !settingsReadable) ReloadOptions();};
  ReloadOptions();
  start.Click+=async (o,e)=>await StartServer();
  stop.Click+=async (o,e)=>await RequestStop();
  save.Click+=async (o,e)=>{try {await Request("save", token, port); status.Text="Gespeichert.";} catch(Exception ex){Error(ex);}};
  import.Click+=(o,e)=>Import();
  FormClosing+=(o,e)=>{if(busy || server!=null) {e.Cancel=true; if(server!=null && !stopping) {
      if(MessageBox.Show(this,"Der Server läuft noch. Welt speichern und den Server stoppen? Das Fenster bleibt bis dahin geöffnet.","PCDS",MessageBoxButtons.YesNo)==DialogResult.Yes) { var pending=RequestStop(); }
    } else System.Media.SystemSounds.Beep.Play(); }};
 }
 Control PathRow(string title,TextBox field) {
  var row=new TableLayoutPanel{ Dock=DockStyle.Fill, AutoSize=true, ColumnCount=3 };
  row.ColumnStyles.Add(new ColumnStyle(SizeType.Absolute,155));
  row.ColumnStyles.Add(new ColumnStyle(SizeType.Percent,100));
  row.ColumnStyles.Add(new ColumnStyle(SizeType.AutoSize));
  row.Controls.Add(new Label{Text=title,AutoSize=true,Anchor=AnchorStyles.Left});
  field.Dock=DockStyle.Fill; field.Anchor=AnchorStyles.Left|AnchorStyles.Right;
  row.Controls.Add(field);
  var button=new Button{Text="Auswählen…",AutoSize=true};
  button.Click+=(o,e)=>{if(busy || server!=null)return; using(var dlg=new FolderBrowserDialog()){
    dlg.Description=title; if(Directory.Exists(field.Text))dlg.SelectedPath=field.Text;
    if(dlg.ShowDialog(this)==DialogResult.OK)field.Text=dlg.SelectedPath;
  }}; row.Controls.Add(button);
  return row;
 }
 static string SteamDirectory() {
  using(var key=Microsoft.Win32.Registry.CurrentUser.OpenSubKey(@"Software\Valve\Steam")){
   var p=key==null ? null : Convert.ToString(key.GetValue("SteamPath"));
   return String.IsNullOrEmpty(p) ? Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86),"Steam") : p;
  }
 }
 static string FindGame() {
  string steamRoot=SteamDirectory(); var roots=new System.Collections.Generic.List<string>{steamRoot};
  var vdf=Path.Combine(steamRoot,"steamapps","libraryfolders.vdf");
  try { if(File.Exists(vdf)) foreach(Match m in Regex.Matches(File.ReadAllText(vdf),"\"path\"\\s*\"([^\"]+)\"")) roots.Add(m.Groups[1].Value.Replace(@"\\",@"\")); } catch(IOException) {}
  return roots.Select(x=>Path.Combine(x,"steamapps","common","The Planet Crafter")).FirstOrDefault(Directory.Exists)??"";
 }
 static string FileHash(string path) {
  using(var sha=SHA256.Create()) using(var file=File.OpenRead(path)) return BitConverter.ToString(sha.ComputeHash(file)).Replace("-","").ToLowerInvariant();
 }
 static string Quote(string s) {
  if(s.IndexOf('"')>=0) throw new InvalidOperationException("Ungültiges Anführungszeichen in einem Pfad.");
  int trailing=s.Length-s.TrimEnd('\\').Length; return "\""+s+new string('\\',trailing)+"\"";
 }
 static bool Below(string folder,string root) {
  if(String.IsNullOrWhiteSpace(root)) return false;
  string origin=Path.GetFullPath(root).TrimEnd('\\','/');
  string target=Path.GetFullPath(folder).TrimEnd('\\','/');
  return target.Equals(origin,StringComparison.OrdinalIgnoreCase) || target.StartsWith(origin+Path.DirectorySeparatorChar,StringComparison.OrdinalIgnoreCase);
 }
 static void CheckStateDestination(string folder,string gamePath) {
  if(Below(folder,gamePath) || Below(folder,SteamDirectory()))
   throw new InvalidOperationException("Bitte einen separaten Datenordner außerhalb der Steam- und Spielinstallation auswählen.");
  for(DirectoryInfo dir=new DirectoryInfo(folder);dir!=null;dir=dir.Parent) {
   if(dir.Name.Equals("steamapps",StringComparison.OrdinalIgnoreCase))
    throw new InvalidOperationException("Der Datenordner darf nicht in einer Steam-Spielebibliothek liegen.");
   FileAttributes flags;
   try { flags=File.GetAttributes(dir.FullName); }
   catch(FileNotFoundException) { continue; }
   catch(DirectoryNotFoundException) { continue; }
   if((flags&FileAttributes.ReparsePoint)!=0)
    throw new InvalidOperationException("Bitte einen lokalen Datenordner ohne Ordnerverknüpfungen auswählen.");
  }
 }
 static void CheckPluginFree(string folder) {
  string plugins=Path.Combine(folder,"plugins");
  try { File.GetAttributes(plugins); }
  catch(FileNotFoundException) { return; }
  catch(DirectoryNotFoundException) { return; }
  throw new InvalidOperationException("Diese Windows-Vorschau startet ohne WASM-Plugins. Bitte einen anderen Datenordner wählen. Der vorhandene Plugins-Ordner bleibt unverändert.");
 }
 static void CheckSnapshot(string world) {
  if(File.Exists(world+".snapshot") || Directory.Exists(world+".snapshot"))
   throw new InvalidOperationException("Neben der Welt liegt eine Snapshot-Datei. Unter Linux sauber als regulären JSON-Spielstand speichern/exportieren. Den Snapshot nicht löschen.");
 }
 void Toggle() {
  bool idle=Idle;
  start.Enabled=idle && settingsReadable; import.Enabled=start.Enabled; game.ReadOnly=!idle; state.ReadOnly=!idle;
  editable.Enabled=idle && settingsReadable; worldChoice.Enabled=import.Enabled; useWorld.Enabled=import.Enabled; reloadOptions.Enabled=idle;
  stop.Enabled=server!=null && !stopping; save.Enabled=stop.Enabled;
 }
 void Error(Exception e) { string detail=e is PathTooLongException ? "Pfad zu lang. ZIP z. B. nach D:\\PCDS entpacken und D:\\PCDS-Daten als Datenordner wählen." : e.Message; status.Text="Fehler: "+detail; Append("Fehler: "+detail); }
 void Append(string s) {
  if(IsDisposed || !IsHandleCreated)return;
  if(InvokeRequired) {try { BeginInvoke((Action)(()=>Append(s))); } catch(InvalidOperationException){}; return;}
  if(log.TextLength>50000) {log.Select(0,20000);log.SelectedText="";}
  log.AppendText(s+Environment.NewLine);
  var match=Regex.Match(s,@"invite code ([A-Za-z0-9_-]+)");
  if(match.Success && server!=null) code.Text=match.Groups[1].Value;
 }
 void Import() {
  if(!Idle || !settingsReadable)return;
  try {
   string folder=DataFolder();
   using(var dlg=new OpenFileDialog{Title="Regulären Planet Crafter JSON-Spielstand als Kopie übernehmen",Filter="Spielstand (*.json)|*.json",CheckFileExists=true}){
    if(dlg.ShowDialog(this)!=DialogResult.OK)return;
    CheckSnapshot(dlg.FileName);
    string name=Regex.Replace(Path.GetFileNameWithoutExtension(dlg.FileName),@"[^\p{L}\p{N}_ -]","-").Trim();
    if(name.Length>42)name=name.Substring(0,42).TrimEnd();
    string slug="Import-"+name+"-"+Guid.NewGuid().ToString("N").Substring(0,6);
    Directory.CreateDirectory(folder);
    using(LockFolder(folder)) {
     string container=Path.Combine(folder,"worlds");PlainPath(container);
     string dest=Path.Combine(container,slug);PlainPath(dest);Directory.CreateDirectory(dest);
     File.Copy(dlg.FileName,Path.Combine(dest,"world.json"),false);
     SetWorldChoice(folder,@"worlds\"+slug+@"\world.json");
    }
    selectedWorld.Text="Nächster Start: "+SelectedRelative()+" (Kopie übernommen)";
    status.Text="Spielstand als Kopie übernommen. Das Original wurde nicht geändert.";
   }
  } catch(Exception e) {Error(e);}
 }

static JavaScriptSerializer Json() { return new JavaScriptSerializer { MaxJsonLength=1024*1024, RecursionLimit=48 }; }
 Control Field(string title, Control field) {
  var row=new FlowLayoutPanel {AutoSize=true,Dock=DockStyle.Fill};
  row.Controls.Add(new Label {Text=title, AutoSize=true, MinimumSize=new Size(247,24), TextAlign=ContentAlignment.MiddleLeft});
  row.Controls.Add(field); return row;
 }
 TabPage Page(TabControl tabs,string title,out TableLayoutPanel panel) {
  var p=new TabPage(title); tabs.TabPages.Add(p);
  panel=new TableLayoutPanel {Dock=DockStyle.Fill, Padding=new Padding(16), ColumnCount=1, AutoScroll=true};
  panel.ColumnStyles.Add(new ColumnStyle(SizeType.Percent,100)); p.Controls.Add(panel); return p;
 }
 bool Idle {get{return !busy && server==null;}}
 string DataFolder() {
  string folder=Path.GetFullPath(state.Text.Trim()); CheckStateDestination(folder,game.Text.Trim()); CheckPluginFree(folder);
  if(Directory.Exists(Path.Combine(folder,"bin"))) throw new InvalidOperationException("Bitte einen eigenen Windows-Datenordner wählen, nicht die Linux-Installation.");
  return folder;
 }
 static void PlainPath(string path) {
  try { if((File.GetAttributes(path)&FileAttributes.ReparsePoint)!=0) throw new InvalidOperationException("Keine Verknüpfungen im verwalteten Pfad verwenden: "+Path.GetFileName(path)); }
  catch(FileNotFoundException){} catch(DirectoryNotFoundException){}
 }
 static FileStream LockFolder(string folder) {
  string file=Path.Combine(folder,".launcher-session.lock"); PlainPath(file);
  try {return new FileStream(file,FileMode.OpenOrCreate,FileAccess.ReadWrite,FileShare.None);}
  catch(IOException e){throw new IOException("Der Datenordner wird bereits von einem anderen Launcher benutzt oder ist nicht beschreibbar.",e);}
 }
 static string ExistingText(string path,int maxBytes=1024*1024) {
  PlainPath(path);
  try {
   using(var f=new FileStream(path,FileMode.Open,FileAccess.Read,FileShare.Read))
   using(var reader=new StreamReader(f,new UTF8Encoding(false,true),true)){
    if(f.Length>maxBytes)throw new InvalidDataException("Datei zu groß: "+Path.GetFileName(path));
    return reader.ReadToEnd();
   }
  } catch(FileNotFoundException){return null;} catch(DirectoryNotFoundException){return null;}
 }
 static Dictionary<string,object> ReadObject(string value,int maxChars=1024*1024) {
  if(value==null) return new Dictionary<string,object>(StringComparer.Ordinal);
  var parser=Json(); parser.MaxJsonLength=maxChars;
  var d=parser.DeserializeObject(value) as Dictionary<string,object>;
  if(d==null) throw new InvalidDataException("Konfiguration muss ein JSON-Objekt sein.");
  return d;
 }
 static Dictionary<string,object> Group(Dictionary<string,object> root,string key,bool create) {
  object item;
  if(!root.TryGetValue(key,out item)){
   var d=new Dictionary<string,object>(); if(create)root[key]=d; return d;
  }
  var result=item as Dictionary<string,object>;
  if(result==null)throw new InvalidDataException("Ungültige Gruppe in rules.json: "+key);
  return result;
 }
 static object Value(Dictionary<string,object> group,string key,object fallback) {
  object value; return group.TryGetValue(key,out value)?value:fallback;
 }
 static bool Boolean(Dictionary<string,object> group,string key,bool fallback) {
  object v=Value(group,key,fallback); if(!(v is bool))throw new InvalidDataException("Ungültiger Schalter: "+key); return (bool)v;
 }
 static int Number(Dictionary<string,object> group,string key,int fallback,NumericUpDown field) {
  object v=Value(group,key,fallback); if(!(v is int) || (int)v<field.Minimum || (int)v>field.Maximum)
   throw new InvalidDataException("Ungültiger Zahlenwert: "+key); return (int)v;
 }
 static readonly string[] DlcNames={"Humble","Toxicity","Magnetaris"};
 string SelectedRelative() {
  if(worldChoice.SelectedIndex<0) return "world.json"; return (string)worldChoice.SelectedItem;
 }
 string ManagedWorld(string folder,string relative) {
  if(relative=="world.json"){var main=Path.Combine(folder,relative);PlainPath(main);return main;}
  if(!Regex.IsMatch(relative,@"\Aworlds\\[\p{L}\p{N}_ -]{1,56}\\world\.json\z") || relative.Split('\\')[1].EndsWith(" "))
   throw new InvalidDataException("Ungültige Auswahl im verwalteten Weltordner.");
  var container=Path.Combine(folder,"worlds"); PlainPath(container);
  var world=Path.Combine(folder,relative); PlainPath(Path.GetDirectoryName(world)); PlainPath(world);
  if(!File.Exists(world))throw new FileNotFoundException("Die ausgewählte Welt fehlt. Bitte Weltliste neu laden.");
  return world;
 }
 void RefreshWorlds(string folder,string keep) {
  worldChoice.Items.Clear(); worldChoice.Items.Add("world.json");
  var home=Path.Combine(folder,"worlds"); PlainPath(home);
  if(Directory.Exists(home)) foreach(string dir in Directory.EnumerateDirectories(home).OrderBy(x=>x)) {
   string rel=@"worlds\"+Path.GetFileName(dir)+@"\world.json";
   try{ManagedWorld(folder,rel);worldChoice.Items.Add(rel);}
   catch(IOException){} catch(InvalidOperationException){} catch(InvalidDataException){}
  }
  int i=worldChoice.Items.IndexOf(keep??"");worldChoice.SelectedIndex=i<0?0:i; UpdateWorldLabel();
 }
 void UpdateWorldLabel() {
  string persisted="world.json"; try {persisted=Value(ReadObject(prefsSource),"world","world.json") as string;} catch(ArgumentException){} catch(InvalidDataException){} selectedWorld.Text="Ausgewählt: "+SelectedRelative()+"   |   Nächster Start: "+(persisted??"world.json");
  loadedWorld.Text=activeWorld==null?"Geladen: keine Welt":"Geladen: "+activeWorld;
 }
 void ReloadOptions() {
  if(!Idle)return;
  loadedFolder=null; rulesSource=null; prefsSource=null; settingsReadable=false;
  try {
   var folder=DataFolder();
   rulesSource=ExistingText(Path.Combine(folder,"rules.json"));
   prefsSource=ExistingText(Path.Combine(folder,"launcher-settings.json"));
   var rules=ReadObject(rulesSource); var prefs=ReadObject(prefsSource);
   var sv=Group(rules,"save",false); var w=Group(rules,"world",false); var lim=Group(rules,"limits",false);
   steam.Checked=Boolean(prefs,"steam",true); pause.Checked=Boolean(w,"pauseWhenEmpty",false);
   autosave.Value=Number(sv,"autosaveMinutes",5,autosave);
   backups.Value=Number(sv,"backupsKept",24,backups);
   backupEvery.Value=Number(sv,"backupMinutes",60,backupEvery);
   maxPlayers.Value=Number(lim,"maxPlayers",16,maxPlayers);
   var raw=Value(w,"dlcPlanets",new object[0]) as object[];
   if(raw==null || raw.Any(x=>!(x is string)))throw new InvalidDataException("world.dlcPlanets muss eine Namensliste sein.");
   for(int i=0;i<dlcs.Length;i++) dlcs[i].Checked=raw.Contains(DlcNames[i]);
   RefreshWorlds(folder,Value(prefs,"world","world.json") as string);
   loadedFolder=folder; settingsReadable=true;
   optionStatus.Text="Geladen. Änderungen gelten beim nächsten Start nach „Übernehmen“.";
  }catch(Exception e){optionStatus.Text="Nicht geladen: "+e.Message;}
  Toggle();
 }
 static void AtomicConfig(string path,string previous,Dictionary<string,object> value) {
  if(ExistingText(path)!=previous)throw new IOException("Konfiguration wurde außerhalb des Launchers geändert. Bitte neu laden.");
  var temp=path+"."+Guid.NewGuid().ToString("N").Substring(0,12)+".tmp";
  try{
   byte[] data=new UTF8Encoding(false).GetBytes(Json().Serialize(value)+Environment.NewLine);
   using(var f=new FileStream(temp,FileMode.CreateNew,FileAccess.Write,FileShare.None)){f.Write(data,0,data.Length);f.Flush(true);}
   if(previous==null)File.Move(temp,path);else File.Replace(temp,path,path+"."+DateTime.UtcNow.ToString("yyyyMMdd-HHmmss")+"-"+Guid.NewGuid().ToString("N").Substring(0,8)+".bak");
  }finally{if(File.Exists(temp))File.Delete(temp);}
 }
 void ApplyOptions() {
  if(!Idle || !settingsReadable)return;
  try{
   string folder=DataFolder();
   if(!String.Equals(folder,loadedFolder,StringComparison.OrdinalIgnoreCase))throw new IOException("Bitte zuerst Optionen für den neuen Datenordner laden.");
   Directory.CreateDirectory(folder);
   using(LockFolder(folder)) {
    var path=Path.Combine(folder,"rules.json"); var pp=Path.Combine(folder,"launcher-settings.json");
    if(ExistingText(path)!=rulesSource || ExistingText(pp)!=prefsSource)throw new IOException("Konfiguration wurde verändert. Bitte neu laden.");
    var r=ReadObject(rulesSource); var w=Group(r,"world",true);var s=Group(r,"save",true); var l=Group(r,"limits",true);
    w["pauseWhenEmpty"]=pause.Checked;
    var prior=(object[])Value(w,"dlcPlanets",new object[0]);
    w["dlcPlanets"]=prior.Where(x=>!DlcNames.Contains((string)x)).Concat(DlcNames.Where((x,i)=>dlcs[i].Checked)).ToArray();
    s["autosaveMinutes"]=(int)autosave.Value;s["backupsKept"]=(int)backups.Value;s["backupMinutes"]=(int)backupEvery.Value;
    l["maxPlayers"]=(int)maxPlayers.Value;
    var pref=ReadObject(prefsSource); pref["steam"]=steam.Checked; pref["world"]=SelectedRelative();
    AtomicConfig(path,rulesSource,r);
    rulesSource=ExistingText(path);
    AtomicConfig(pp,prefsSource,pref);
    prefsSource=ExistingText(pp);
   }
   optionStatus.Text="Übernommen. Gilt beim nächsten Start.";
  }catch(Exception e){optionStatus.Text="Nicht vollständig übernommen: "+e.Message; Error(e);}
 }
 void SetWorldChoice(string folder,string rel) {
  var path=Path.Combine(folder,"launcher-settings.json"); var old=ExistingText(path);var p=ReadObject(old);p["world"]=rel;
  AtomicConfig(path,old,p);prefsSource=ExistingText(path);RefreshWorlds(folder,rel);
 }
 static void CheckExternalControls(Dictionary<string,object> rules) {
  var update=Group(rules,"update",false);var chat=Group(rules,"chat",false);var copy=Group(rules,"backup",false);
  if(Boolean(update,"auto",false) || new[]{"exec","webhooks"}.Any(k=>chat.ContainsKey(k) && (!(chat[k] is object[]) || ((object[])chat[k]).Length>0)) ||
     !String.IsNullOrEmpty(Value(copy,"s3Bucket","") as string))
   throw new InvalidOperationException("Diese portable Vorschau startet keine automatischen Updates, Chat-Hooks oder externen Backups. Bitte einen eigenen Datenordner wählen.");
 }
 const string CrateUrl = "https://static.crates.io/crates/steamworks-sys/steamworks-sys-0.13.0.crate";
 const string CrateSha = "ae139f051204a4af015d4f0ed3a1f7a51020d03a44c7cf249168c543d88131e9";
 const string CrateMember = "steamworks-sys-0.13.0/lib/steam/redistributable_bin/win64/steam_api64.dll";
 const int CrateLimit = 8*1024*1024, ScanLimit = 96*1024*1024, DllLimit = 1024*1024;
 static string BytesHash(byte[] bytes) {
  using(var sha=SHA256.Create()) return BitConverter.ToString(sha.ComputeHash(bytes)).Replace("-","").ToLowerInvariant();
 }
 static void ValidateDll(byte[] bytes) {
  if(bytes.Length<65536 || bytes.Length>DllLimit || BytesHash(bytes)!=SteamApiSha)
   throw new InvalidDataException("Steamworks-DLL stimmt nicht mit der geprüften x64-Version überein.");
  if(bytes[0]!=77 || bytes[1]!=90) throw new InvalidDataException("Kein Windows-PE.");
  int at=BitConverter.ToInt32(bytes,60);
  if(at<64 || at>bytes.Length-26 || BitConverter.ToUInt32(bytes,at)!=0x00004550
     || BitConverter.ToUInt16(bytes,at+4)!=0x8664 || BitConverter.ToUInt16(bytes,at+24)!=0x20b)
   throw new InvalidDataException("Die DLL ist kein Windows-x64-PE.");
 }
 static byte[] ReadLocalDll(string path) {
  using(var stream=new FileStream(path,FileMode.Open,FileAccess.Read,FileShare.Read)) {
   if(stream.Length<65536 || stream.Length>DllLimit) throw new InvalidDataException("Unerwartete Größe der Steamworks-DLL.");
   byte[] bytes=new byte[(int)stream.Length];
   ReadExact(stream,bytes,bytes.Length);
   ValidateDll(bytes); return bytes;
  }
 }
 static void ReadExact(Stream stream,byte[] buf,int count) {
  int at=0;
  while(at<count) {
   int nr=stream.Read(buf,at,count-at);
   if(nr==0) throw new EndOfStreamException("Steamworks-Archiv ist unvollständig.");
   at+=nr;
  }
 }
 static byte[] ExtractPinnedDll(byte[] crate) {
  if(crate.Length>CrateLimit || BytesHash(crate)!=CrateSha)
   throw new InvalidDataException("Prüfsumme des Steamworks-Pakets stimmt nicht. Nichts installiert.");
  using(var raw=new MemoryStream(crate,false))
  using(var tar=new System.IO.Compression.GZipStream(raw,System.IO.Compression.CompressionMode.Decompress)) {
   byte[] hdr=new byte[512], scratch=new byte[8192], result=null;
   long seen=0;
   while(true) {
    ReadExact(tar,hdr,hdr.Length); seen+=hdr.Length;
    if(hdr.All(x=>x==0)) break;
    string name=Encoding.ASCII.GetString(hdr,0,100).TrimEnd('\0');
    // Match one regular member in the pinned archive. All other data are only skipped.
    long size=Convert.ToInt64(Encoding.ASCII.GetString(hdr,124,12).Trim(' ','\0'),8);
    if(size<0 || size>ScanLimit || seen>ScanLimit-size-512)
     throw new InvalidDataException("Steamworks-Archiv überschreitet das Entpacklimit.");
    int padding=(int)((512-(size%512))%512);
    if(name==CrateMember) {
     if(result!=null || (hdr[156]!=0 && hdr[156]!='0') || size<65536 || size>DllLimit)
      throw new InvalidDataException("Unerwarteter Steamworks-Dateieintrag im Archiv.");
     result=new byte[(int)size]; ReadExact(tar,result,result.Length);
    } else {
     for(long remain=size;remain>0;) {
      int n=(int)Math.Min(remain,scratch.Length); ReadExact(tar,scratch,n); remain-=n;
     }
    }
    ReadExact(tar,scratch,padding); seen+=size+padding;
   }
   if(result==null)throw new FileNotFoundException("Geprüfte Steamworks-DLL fehlt im Archiv.");
   ValidateDll(result); return result;
  }
 }
 static byte[] DownloadPinnedDll() {
  // HTTPS/TLS 1.2 with platform trust; no redirects, authentication or default credentials.
  ServicePointManager.SecurityProtocol=(SecurityProtocolType)3072;
  var req=(HttpWebRequest)WebRequest.Create(CrateUrl);
  req.Timeout=12000; req.ReadWriteTimeout=12000; req.AllowAutoRedirect=false;
  req.UseDefaultCredentials=false; req.Credentials=null;
  var watch=Stopwatch.StartNew();
  using(var response=(HttpWebResponse)req.GetResponse()) {
   if(response.StatusCode!=HttpStatusCode.OK || response.ContentLength>CrateLimit)
    throw new IOException("Unerwartete Antwort des Steamworks-Paketservers.");
   using(var stream=response.GetResponseStream()) using(var content=new MemoryStream()) {
    byte[] b=new byte[32768];
    while(true) {
     if(watch.Elapsed>TimeSpan.FromSeconds(60)) throw new TimeoutException("Steamworks-Download hat zu lange gedauert.");
     int read=stream.Read(b,0,b.Length); if(read==0)break;
     if(content.Length+read>CrateLimit) throw new IOException("Steamworks-Download überschreitet das Größenlimit.");
     content.Write(b,0,read);
    }
    return ExtractPinnedDll(content.ToArray());
   }
  }
 }
 static void AdoptDll(byte[] bytes,string dest) {
  ValidateDll(bytes);
  string deps=Path.GetDirectoryName(dest); Directory.CreateDirectory(deps);
  string tmp=Path.Combine(deps,".steam-api-"+Guid.NewGuid().ToString("N").Substring(0,12)+".tmp");
  try {
   using(var file=new FileStream(tmp,FileMode.CreateNew,FileAccess.Write,FileShare.None)) {
    file.Write(bytes,0,bytes.Length); file.Flush(true);
   }
   try { File.Move(tmp,dest); }
   catch(IOException) { if(!File.Exists(dest))throw; }
   ReadLocalDll(dest); // Validate the actual installed bytes even if another instance won.
  } finally { if(File.Exists(tmp))File.Delete(tmp); }
 }
 async Task<string> ChooseSteamApi(string folder,string gamePath) {
  string cached=Path.Combine(folder,"dependencies","steam_api64.dll");
  if(File.Exists(cached)) {
   try { await Task.Run(()=>ReadLocalDll(cached)); }
   catch(InvalidDataException e) { throw new InvalidOperationException("Die Steamworks-DLL im Datenordner ist beschädigt oder falsch. Wähle einen neuen Datenordner.",e); }
   Append("Steamworks: geprüfter lokaler Cache."); return cached;
  }
  string[] local={
   Path.Combine(package,"steam_api64.dll"),
   Path.Combine(package,"dependencies","steam_api64.dll"),
   Path.Combine(SteamDirectory(),"steam_api64.dll"),
   Path.Combine(gamePath,"Planet Crafter_Data","Plugins","x86_64","steam_api64.dll")
  };
  string found=await Task.Run(()=>{
   foreach(var file in local.Distinct(StringComparer.OrdinalIgnoreCase)) {
    if(!File.Exists(file)) continue;
    byte[] bytes;
    try{bytes=ReadLocalDll(file);}catch(InvalidDataException){continue;}catch(IOException){continue;}catch(UnauthorizedAccessException){continue;}
    AdoptDll(bytes,cached); return file;
   }
   return null;
  });
  if(found!=null) {
   Append("Steamworks: passende lokale DLL gefunden und geprüft."); return cached;
  }
  var answer=MessageBox.Show(this,"Keine kompatible Steamworks-DLL lokal gefunden.\n\nJetzt das geprüfte Paket automatisch von crates.io laden (ca. 5 MB, kein Login)?\n\nJa: automatisch laden · Nein: lokale DLL auswählen · Abbrechen: nichts laden.",
   "Steamworks einmalig einrichten",MessageBoxButtons.YesNoCancel,MessageBoxIcon.Question);
  if(answer==DialogResult.Cancel) throw new OperationCanceledException("Steamworks-Einrichtung abgebrochen.");
  if(answer==DialogResult.Yes) {
   status.Text="Steamworks wird einmalig geladen und geprüft …";
   try {
    await Task.Run(()=>AdoptDll(DownloadPinnedDll(),cached));
    Append("Steamworks: aus dem gepinnten Paket von crates.io geladen und geprüft.");
    return cached;
   } catch(Exception e) {
    Append("Steamworks-Download fehlgeschlagen: "+e.Message);
    var useLocal=MessageBox.Show(this,"Automatischer Steamworks-Download fehlgeschlagen. Jetzt eine kompatible lokale DLL auswählen?\n\n"+e.Message,
     "Steamworks einrichten",MessageBoxButtons.YesNo,MessageBoxIcon.Warning);
    if(useLocal!=DialogResult.Yes) throw;
   }
  }
  using(var dlg=new OpenFileDialog{
    Title="Kompatible lokale steam_api64.dll aus dem Steamworks-SDK auswählen",
    Filter="Steamworks-DLL (steam_api64.dll)|steam_api64.dll",CheckFileExists=true}){
   if(dlg.ShowDialog(this)!=DialogResult.OK)
    throw new OperationCanceledException("Keine lokale Steamworks-DLL ausgewählt. Siehe START-HERE.de.txt im Paketordner.");
   string chosen=dlg.FileName;
   await Task.Run(()=>AdoptDll(ReadLocalDll(chosen),cached));
   Append("Steamworks: ausgewählte lokale DLL geprüft."); return cached;
  }
 }
 string Stage(string folder,string dll) {
  string exe=Path.Combine(package,"pcds.exe"); if(!File.Exists(exe)) throw new FileNotFoundException("pcds.exe fehlt im Paketordner.");
  if(FileHash(dll)!=SteamApiSha) throw new InvalidOperationException("Prüfsumme der lokalen Steamworks-DLL stimmt nicht.");
  string key=FileHash(exe).Substring(0,12)+"-"+FileHash(dll).Substring(0,12);
  string runtime=Path.Combine(folder,"runtime",key);
  Directory.CreateDirectory(runtime);
  CopyVerified(exe,Path.Combine(runtime,"pcds.exe"));
  CopyVerified(dll,Path.Combine(runtime,"steam_api64.dll"));
  return Path.Combine(runtime,"pcds.exe");
 }
 static void CopyVerified(string from,string to) {
  if(!File.Exists(to)) {
   string tmp=Path.Combine(Path.GetDirectoryName(to),".pcds-"+Guid.NewGuid().ToString("N").Substring(0,16)+".tmp");
   try{File.Copy(from,tmp,false); try{File.Move(tmp,to);} catch(IOException){if(!File.Exists(to))throw;} }
   finally{if(File.Exists(tmp))File.Delete(tmp);}
  }
  if(FileHash(from)!=FileHash(to)) throw new InvalidOperationException("Prüfsumme im Laufzeitordner stimmt nicht: "+Path.GetFileName(to));
 }
 ProcessStartInfo Command(string exe,string args,string folder,bool useSteam,int adminPort,string secret) {
  var info=new ProcessStartInfo(exe,args){UseShellExecute=false,CreateNoWindow=true,RedirectStandardOutput=true,RedirectStandardError=true,WorkingDirectory=Path.GetDirectoryName(exe),
    StandardOutputEncoding=Encoding.UTF8,StandardErrorEncoding=Encoding.UTF8};
  foreach(string key in info.EnvironmentVariables.Keys.Cast<string>().ToArray()) if(key.StartsWith("PCDS_",StringComparison.OrdinalIgnoreCase)) info.EnvironmentVariables.Remove(key);
  info.EnvironmentVariables["PCDS_HOME"]=folder;
  info.EnvironmentVariables["PCDS_STEAM"]=useSteam?"on":"off";
  info.EnvironmentVariables["PCDS_LISTEN"]="off";
  info.EnvironmentVariables["PCDS_ADMIN"]=adminPort>0 ? "127.0.0.1:"+adminPort : "off";
  if(adminPort>0)info.EnvironmentVariables["PCDS_ADMIN_TOKEN"]=secret;
  info.EnvironmentVariables["PCDS_DEV"]="water-follow";
  return info;
 }
 async Task CheckedCommand(ProcessStartInfo info) {
  using(var p=new Process {StartInfo=info}) {
   p.OutputDataReceived+=(o,e)=>{if(e.Data!=null)Append(e.Data);};
   p.ErrorDataReceived+=(o,e)=>{if(e.Data!=null)Append(e.Data);};
   if(!p.Start())throw new InvalidOperationException("Einrichtung konnte nicht gestartet werden.");
   p.BeginOutputReadLine(); p.BeginErrorReadLine();
   await Task.Run(()=>p.WaitForExit());
   if(p.ExitCode!=0) throw new InvalidOperationException("Einrichtung fehlgeschlagen (Exit "+p.ExitCode+"). Details stehen im Protokoll.");
  }
 }
 async Task StartServer() {
  if(!Idle || !settingsReadable)return;
  busy=true; Toggle(); code.Clear(); status.Text="Einrichtung wird geprüft …";
  Process pending=null;
  try {
   string gamePath=Path.GetFullPath(game.Text.Trim()), folder=DataFolder();
   if(!File.Exists(Path.Combine(gamePath,"Planet Crafter.exe"))) throw new InvalidOperationException("Bitte den lokalen Steam-Ordner von The Planet Crafter wählen.");
   string manifest=Path.GetFullPath(Path.Combine(gamePath,@"..\..\appmanifest_1284190.acf"));
   if(!File.Exists(manifest) || !Regex.IsMatch(File.ReadAllText(manifest),"\"buildid\"\\s*\"27444506\""))
    throw new InvalidOperationException("Diese Vorschau benötigt die Steam-Installation mit Build 27444506 (Spiel 2.210).");
   Directory.CreateDirectory(folder);
   worldSession=LockFolder(folder);
   var p=ReadObject(ExistingText(Path.Combine(folder,"launcher-settings.json")));
   var r=ReadObject(ExistingText(Path.Combine(folder,"rules.json")));
   CheckExternalControls(r);
   string relative=Value(p,"world","world.json") as string;
   if(relative==null)throw new InvalidDataException("Ungültige Weltwahl. Bitte Welt neu auswählen.");
   string world=ManagedWorld(folder,relative); CheckSnapshot(world);
   string tables=TablesDirectory(folder);
   bool useSteam=Boolean(p,"steam",true);
   string dll=await ChooseSteamApi(folder,gamePath);
   string exe=await Task.Run(()=>Stage(folder,dll));
   if(!File.Exists(Path.Combine(tables,"buildid"))) {
    if(Directory.Exists(tables)) throw new InvalidOperationException("Die Spieltabellen sind unvollständig. Bitte einen anderen Datenordner wählen.");
    Append("Lese Spieltabellen im neuen Format "+TablesFormat+" aus der lokalen Steam-Installation ein.");
    string staging=Path.Combine(folder,"tables-prep-"+Guid.NewGuid().ToString("N"));
    await CheckedCommand(Command(exe,"read-game "+Quote(gamePath)+" "+Quote(staging),folder,false,0,null));
    CheckTables(staging); Directory.Move(staging,tables);
   }
   CheckTables(tables);
   if(!File.Exists(world)) await CheckedCommand(Command(exe,"new-save "+Quote(world)+" "+Quote(tables),folder,false,0,null));
   if(!File.Exists(world)) throw new InvalidOperationException("Die Einrichtung hat keinen Spielstand erzeugt.");
   CheckPluginFree(folder);
   var listener=new TcpListener(IPAddress.Loopback,0); listener.Start();
   try{port=((IPEndPoint)listener.LocalEndpoint).Port;} finally{listener.Stop();}
   var secret=new byte[32]; using(var rng=RandomNumberGenerator.Create())rng.GetBytes(secret);
   token=BitConverter.ToString(secret).Replace("-","");
   int run=++generation;
   pending=new Process {StartInfo=Command(exe,"serve "+Quote(tables)+" "+Quote(world),folder,useSteam,port,token),EnableRaisingEvents=true};
   pending.OutputDataReceived+=(o,e)=>{if(e.Data!=null)Append(e.Data);}; pending.ErrorDataReceived+=(o,e)=>{if(e.Data!=null)Append(e.Data);};
   pending.Exited+=(o,e)=>{try {BeginInvoke((Action)(()=>Finished(run,(Process)o)));}catch(InvalidOperationException){}};
   server=pending; activeWorld=relative;UpdateWorldLabel();
   if(!pending.Start())throw new InvalidOperationException("Der Server konnte nicht gestartet werden.");
   pending.BeginOutputReadLine(); pending.BeginErrorReadLine(); pending=null;
   status.Text=useSteam?"Gestartet. Joincode folgt bei erfolgreicher Steam-Anmeldung.":"Gestartet. Offline: keine Spieler können beitreten.";
  }catch(Exception e){
   if(pending!=null) {
    bool active=false; try{active=!pending.HasExited;}catch(InvalidOperationException){}
    if(!active){ if(server==pending)server=null; pending.Dispose(); }
   }
   Error(e);
  }finally{if(server==null){if(worldSession!=null){worldSession.Dispose();worldSession=null;}activeWorld=null;UpdateWorldLabel();}busy=false;Toggle();}
 }
 internal static string TablesDirectory(string folder) {
  return Path.Combine(folder,"tables-"+Fingerprint+"-f"+TablesFormat+"-links1");
 }
 internal static void CheckTables(string folder) {
  PlainPath(folder);
  if(!File.Exists(Path.Combine(folder,"netdata.json")) || (ExistingText(Path.Combine(folder,"buildid"))??"").Trim()!=Fingerprint)
   throw new InvalidOperationException("Die eingelesenen Spieldaten sind nicht der erwartete 2.210-Build.");
  if((ExistingText(Path.Combine(folder,"tables-format"))??"").Trim()!=TablesFormat)
   throw new InvalidOperationException("Die Spieltabellen haben nicht Format "+TablesFormat+". Der alte Spielstand wird nicht geändert.");
  var counts=new Dictionary<string,int>{{"Prime",156},{"Humble",76},{"Selenea",11},{"Toxicity",142},{"Aqualis",52},{"Skeo",98},{"Magnetaris",145}};
  var water=new Dictionary<string,object>[0];
  foreach(var pair in counts) {
   const int sceneLimit=2*1024*1024;
   var scene=ReadObject(ExistingText(Path.Combine(folder,"scenes",pair.Key+".json"),sceneLimit),sceneLimit);
   var rows=Value(scene,"waterSurfaces",null) as System.Collections.IEnumerable;
   var surfaces=rows==null ? new Dictionary<string,object>[0] : rows.Cast<object>().OfType<Dictionary<string,object>>().ToArray();
   if(surfaces.Length!=pair.Value || surfaces.Any(r=>!Object.Equals(Value(r,"ignoreForEnergyDetection",null),true) ||
       !(Value(r,"box",null) is Dictionary<string,object>)))
    throw new InvalidOperationException("Wasserflächen unvollständig für "+pair.Key+".");
   if(pair.Key=="Magnetaris") {
    var links=Value(scene,"linkedSpawns",null) as System.Collections.IEnumerable;
    if(links==null || links.Cast<object>().OfType<Dictionary<string,object>>().Count()!=19)
     throw new InvalidOperationException("Die 19 Szenenverknüpfungen für Magnetaris fehlen oder sind unvollständig.");
   }
   if(pair.Key=="Humble") water=surfaces;
  }
  if(water.Count(HumbleIceMountain)!=1)
   throw new InvalidOperationException("Die dynamische Humble-Wasserfläche IceMountain fehlt oder ist nicht eindeutig.");
  if(water.Count(HumbleCrystalFields)!=1)
   throw new InvalidOperationException("Die dynamische Humble-Wasserfläche CrystalFields fehlt oder ist nicht eindeutig.");
 }
 static bool HumbleIceMountain(Dictionary<string,object> row) {
  return HumbleWaterSurface(row,"TerraformStage7-Herbs","TerraformStage8-Trees",
   463.19995,1292.3,197.6,222.0,222.2642,3.8406825,1.0,5.593,-0.13235155,0.9912029);
 }
 static bool HumbleCrystalFields(Dictionary<string,object> row) {
  return HumbleWaterSurface(row,"TerraformStage6-Moss","TerraformStage7-Herbs",
   1393.0,567.0,271.02573,274.42572,274.95413,2.8650403,1.2496468,4.603801,0.3288748,0.9443735);
 }
 static bool HumbleWaterSurface(Dictionary<string,object> row,string first,string last,
      double x,double z,double yStart,double yEnd,double boxY,double sx,double sy,double sz,double qy,double qw) {
  var root=Value(row,"root",null) as Dictionary<string,object>;
  var box=Value(row,"box",null) as Dictionary<string,object>;
  if(!Object.Equals(Value(row,"active",null),true) || !Object.Equals(Value(row,"ignoreForEnergyDetection",null),true) ||
     Value(row,"storyInterpolation",null)!=null || root==null || box==null ||
     !WaterVector(root,"position",0.002,x,yEnd,z) || !WaterVector(root,"rotation",0.0001,0,qy,0,qw) ||
     !WaterVector(box,"position",0.002,x,boxY,z) || !WaterVector(box,"rotation",0.0001,0,qy,0,qw) ||
     !WaterVector(box,"scale",0.002,sx,sy,sz) || !WaterVector(box,"center",0.002,0,-23.389906,0) ||
     !WaterVector(box,"size",0.002,100,46.77979,100)) return false;
  var positioning=Value(row,"positioning",null) as Dictionary<string,object>;
  var activators=Value(row,"activators",null) as System.Collections.IList;
  var activator=activators!=null && activators.Count==1 ? activators[0] as Dictionary<string,object> : null;
  return HumbleCurve(positioning,first,last,x,z,yStart,yEnd) &&
   activator!=null && Object.Equals(Value(activator,"type",null),"WorldUnitPositioning") &&
   HumbleCurve(Value(activator,"fields",null) as Dictionary<string,object>,first,last,x,z,yStart,yEnd);
 }
 static bool HumbleCurve(Dictionary<string,object> curve,string first,string last,double x,double z,double yStart,double yEnd) {
  return curve!=null && Object.Equals(Value(curve,"changePosition",null),true) &&
   Object.Equals(Value(curve,"hideBefore",null),"TerraformStage:"+first) && Value(curve,"hideAfter",null)==null &&
   Object.Equals(Value(curve,"startTerraformStage",null),"TerraformStage:"+first) &&
   Object.Equals(Value(curve,"endTerraformStage",null),"TerraformStage:"+last) &&
   WaterVector(curve,"startPosition",0.002,x,yStart,z) && WaterVector(curve,"endPosition",0.002,x,yEnd,z);
 }
 static bool WaterVector(Dictionary<string,object> data,string key,double tolerance,params double[] expected) {
  var values=Value(data,key,null) as System.Collections.IList;
  if(values==null || values.Count!=expected.Length) return false;
  for(int i=0;i<values.Count;i++){
   object n=values[i];
   if(!(n is int || n is long || n is double || n is decimal || n is float) ||
      !(Math.Abs(Convert.ToDouble(n)-expected[i])<=tolerance)) return false;
  }
  return true;
 }
 void Finished(int run,Process process) {
  if(run!=generation || server!=process)return;
  int result=process.ExitCode; process.Dispose(); server=null; if(worldSession!=null){worldSession.Dispose();worldSession=null;} activeWorld=null;UpdateWorldLabel(); token=null; stopping=false; code.Clear();
  status.Text=result==0?"Server beendet.":"Server beendet (Exit "+result+"). Bitte das Protokoll prüfen.";
  Toggle();
 }
 static Task Request(string action,string secret,int adminPort) {
  return Task.Run(()=>{
   var req=(HttpWebRequest)WebRequest.Create("http://127.0.0.1:"+adminPort+"/api/"+action);
   req.Method="POST"; req.Proxy=null; req.Timeout=8000; req.ReadWriteTimeout=8000; req.AllowAutoRedirect=false;
   req.Headers[HttpRequestHeader.Authorization]="Bearer "+secret; req.ContentLength=0;
   using(var response=(HttpWebResponse)req.GetResponse()) if((int)response.StatusCode>=300)throw new IOException("Unerwartete Antwort "+response.StatusCode);
  });
 }
 async Task RequestStop() {
  if(server==null || stopping)return;
  int run=generation;
  stopping=true; Toggle(); status.Text="Speichern und beenden …";
  try{
   await Request("stop",token,port);
   if(run==generation && server!=null)status.Text="Stopp angefordert. Warte auf den Server …";
   await Task.Delay(TimeSpan.FromSeconds(65));
   if(run==generation && server!=null) {
    stopping=false; Toggle(); status.Text="Der Server läuft noch. Protokoll prüfen; es wurde nichts erzwungen.";
   }
  }catch(Exception e){if(run==generation && server!=null){stopping=false;Toggle();Error(e);}}
 }
}

