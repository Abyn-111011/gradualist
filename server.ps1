$ErrorActionPreference='Stop'
$root=(Split-Path -Parent $MyInvocation.MyCommand.Path).TrimEnd('\')
$l=New-Object Net.HttpListener
$l.Prefixes.Add('http://localhost:8787/')
$l.Start()
$types=@{'.html'='text/html; charset=utf-8';'.json'='application/json; charset=utf-8';'.jpg'='image/jpeg';'.jpeg'='image/jpeg';'.png'='image/png';'.gif'='image/gif';'.webp'='image/webp';'.mp4'='video/mp4';'.webm'='video/webm'}
while($l.IsListening){
 $c=$l.GetContext();$q=$c.Request;$s=$c.Response
 try{
  $p=[Uri]::UnescapeDataString($q.Url.AbsolutePath.TrimStart('/'));if(!$p){$p='index.html'}
  if($p -eq 'data'){$p='data.json'}
  $f=[IO.Path]::GetFullPath((Join-Path $root $p))
  if(!$f.StartsWith($root+'\')){$s.StatusCode=403}
  elseif($q.HttpMethod -eq 'POST'){
   if($q.Headers['Origin'] -eq 'http://localhost:8787' -and ($p -eq 'data.json' -or $p -like 'media/wall.*')){
    $o=[IO.File]::Create("$f.tmp");$q.InputStream.CopyTo($o);$o.Close()
    Move-Item -LiteralPath "$f.tmp" -Destination $f -Force
   }else{$s.StatusCode=403}
  }elseif(Test-Path -LiteralPath $f -PathType Leaf){
   $s.ContentType=$types[[IO.Path]::GetExtension($f).ToLower()];$s.AddHeader('Cache-Control','no-store')
   $b=[IO.File]::ReadAllBytes($f);$s.ContentLength64=$b.Length;$s.OutputStream.Write($b,0,$b.Length)
  }else{$s.StatusCode=404}
 }catch{try{$s.StatusCode=500}catch{}}
 try{$s.Close()}catch{}
}
