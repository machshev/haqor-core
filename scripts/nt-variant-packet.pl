# Packet of Greek variants beside the Syriac, with decoys and the Daniel control.
# See doc/nt-original-language/evidence/variant-review-plan.md. Run from the repository root:
#   perl scripts/nt-variant-packet.pl COLLATION TAGNT LXX WORKDIR
# COLLATION is the joined output of nt-collate.pl; LXX is the CenterBLC folder of .tf files.
use strict; use warnings; use utf8; use open qw(:std :encoding(UTF-8)); use Unicode::Normalize; use List::Util qw(shuffle max min); srand(2412);
my($C,$T,$L,$W)=@ARGV; die "usage\n" unless $W;
sub nf {my $s=lc NFD($_[0]);$s=~s/\p{M}//g;$s=~s/ς/σ/g;$s=~s/[^α-ω]//g;$s}
sub lev {my($a,$b)=@_;my @p=(0..length $b);for my $x(1..length $a){my @c=($x);for my $y(1..length $b){push @c,min($p[$y]+1,$c[$y-1]+1,$p[$y-1]+(substr($a,$x-1,1)ne substr($b,$y-1,1)))}@p=@c}$p[-1]}
sub alike {my($a,$b)=@_;lev($a,$b)<=max(1,int(.34*max(length $a,length $b)))}
my @bn=split / /,'Matt Mark Luke John Acts Rom 1Cor 2Cor Gal Eph Phil Col 1Thess 2Thess 1Tim 2Tim Titus Phlm Heb Jas 1Pet 2Pet 1John 2John 3John Jude Rev';
sub nm {my $r=$_[0];$bn[($r>>16)-40].' '.(($r>>8)&255).':'.($r&255)}
my %h;@h{split //,'ܐܒܓܕܗܘܙܚܛܝܟܠܡܢܣܥܦܨܩܪܫܬ'}=split //,'אבגדהוזחטיכלמנסעפצקרשת';sub heb {my $s=join '',map{$h{$_}//$_}split //,NFD($_[0]);$s=~s/[^א-ת… -]//g;$s}
sub q_ {open my $f,'-|:encoding(UTF-8)','sqlite3','-readonly','-separator',"\t",'data/haqor.db',$_[0] or die;map{chomp;[split /\t/,$_,-1]}<$f>}
my(%g,%p,%c,%s);push @{$g{$_->[0]}},$_->[1] for q_('select ref,word from greek_word order by ref,position');
push @{$p{$_->[0]}},heb($_->[1]) for q_('select ref,word from nt_word join syriac_word using(word_id) order by ref,ord');
my %b3=(MAT=>40,MRK=>41,LUK=>42,JHN=>43);
# the base text is the Curetonian where the notes name it, otherwise the Sinaitic; differing Sinaitic verses are apart
for(['burkitt',\%c],['sinaitic-from-notes',\%s]){my($n,$t)=@$_;open my $f,'<',"src_texts/OldSyriac/$n.tsv" or die;while(<$f>){next if /^#/;chomp;my($r,$x)=split /\t/;my($k,$ch,$v)=$r=~/^(\w+) (\d+):(\d+)/ or next;my $q=($b3{$k}<<16)|($ch<<8)|$v;$t->{$q}=defined $t->{$q}?"$t->{$q} ".heb($x):heb($x)}}
# where the Syriac verses are divided or numbered unlike the Greek
{my %bn;@bn{@bn}=(40..66);my $rf=sub{my($b,$c,$v)=$_[0]=~/^(\S+) (\d+):(\d+)/ or die "@_";($bn{$b}<<16)|($c<<8)|$v};my %t=("Peshitta"=>\%p,"Old Syriac"=>\%c,"Sinaitic"=>\%s);my %n;open my $f,"<","doc/nt-original-language/evidence/verse-alignment.tsv" or die;while(<$f>){next if /^#|^text\t/;chomp;my($k,$g,$x)=split /\t/;my @o;for(split / \+ /,$x){next if $_ eq "-";my($v,$a,$b)=/^(\S+ \S+)(?: (\d+)-(\d+|end))?$/ or die $_;my $y=$t{$k}{$rf->($v)};my @w=ref $y?@$y:split " ",$y//"";push @o,$a?@w[$a-1..($b eq "end"?$#w:$b-1)]:@w}$n{$k}{$rf->($g)}=[@o]}for my $k(keys %n){for my $g(keys %{$n{$k}}){my @o=@{$n{$k}{$g}};if($k eq "Peshitta"){$p{$g}=\@o}elsif(@o){$t{$k}{$g}="@o"}else{delete $t{$k}{$g}}}}}
my(%voc,%gl,%by,%f);# form -> lemma,parse ; parse -> forms ; lemma -> forms
for my $x(glob("'$T/*.txt'")){open my $f,'<',$x;while(<$f>){next unless /^\w{3}\.\d/;chomp;my @c=split /\t/;my($w)=split / /,$c[1];my($k)=split / /,$c[3]//'';my($g,$m)=split /=/,$k;next unless $m;my $n=nf($w);$voc{$n}=1;my($le)=split /=/,$c[4]//'';my $en=lc($c[2]//'');$en=~s/\[.*?\]//g;$m=~s/-[A-Z]$// if $m=~/^N-...-/;$f{$n}={g=>$g,m=>$m,w=>$w,le=>$le} if !$f{$n};$by{$m}{$n}=$g;for my $e(($c[4]=~/=(.*)/)?split(m![/ ,]+!,lc $1):()){$gl{$g}{$e}=1 if length $e>2&&$e!~/^(the|and|not|for|from|with)$/}while(($c[6]//'')=~/(\S+) \(/g){$voc{nf($1)}=1}}}
sub tf {my($n)=@_;open my $f,'<',"$L/$n.tf" or die;my @r;while(<$f>){next if /^\@/;s/\r?\n$//;push @r,$_}shift @r if @r&&$r[0] eq '';map{(split /\t/,$_,-1)[-1]}@r}
my @lw=tf('word');$voc{nf($_)}=1 for @lw;
my(%u,%why,@one);open my $cf,'<',$C or die;open my $ls,'>',"$W/listed.tsv";my %art=map{$_=>1}qw(ο η το του τησ τω τη τον την οι αι τα των τοισ ταισ τουσ τασ);
while(<$cf>){chomp;my($r,$cl,$a,$b,$pos,$w)=split /\t/;my %w=map{$_=>1}split / /,$w;my $n=keys %w;
 my $x=$cl;$x='article' if $cl eq 'sound-alike'&&$art{$a}&&$art{$b};
 # a form no printed text has may still be good Greek, so it is read too
 $x='sound-alike, one witness' if $x eq 'sound-alike'&&$n==1&&"$a $b"!~/^[ηυ]μ(εισ|ων|ιν|ασ) [ηυ]μ(εισ|ων|ιν|ασ)$/;
 my $read=$x!~/^(article|spelling|order|sound-alike, one witness)$/;$why{$x}++;
 print $ls join("\t",nm($r),$r,$read?'read':'listed',$x,$a,$b,$pos,join(' ',sort keys %w)),"\n";next unless $read;
 push @{$u{$r}},{a=>$a,b=>$b,p=>$pos,k=>'real',c=>$x,w=>join(' ',sort keys %w)};push @one,[$r,$a,$b,$x] if $x=~/^one word|^sound/&&$f{$a}&&$f{$b}}
# decoys, one for every eleventh or so real one-word reading, of the same kind and the same part of speech
my @kn=keys %f;my %lem;push @{$lem{$f{$_}{g}}},$_ for sort @kn;my @rf=sort{$a<=>$b}keys %g;my %busy;for my $r(keys %u){for my $v(@{$u{$r}}){my $n=()=$v->{a}=~/\S+/g;$busy{"$r ".int($v->{p}+$_)}=1 for -1..max(1,$n)}}
my %bk;push @{$bk{$_>>16}},$_ for @rf;my($made,%dk)=(0);
for my $o((shuffle sort{$a->[0]<=>$b->[0]||$a->[1].$a->[2] cmp $b->[1].$b->[2]}@one)[0..1599]){my($r,$a,$b)=@$o;my $kind=$f{$a}{g} eq $f{$b}{g}?'same word':alike($a,$b)?'look-alike':'other word';my($pa)=$f{$a}{m}=~/^([A-Z]+)/;
 TRY:for(1..400){my $v=$bk{$r>>16}[rand @{$bk{$r>>16}}];my $i=int rand @{$g{$v}};next if $busy{"$v $i"};my $w=nf($g{$v}[$i]);my $q=$f{$w} or next;my($pq)=$q->{m}=~/^([A-Z]+)/;next if $pq ne $pa;
  my @c;if($kind eq 'same word'){@c=grep{$_ ne $w}@{$lem{$q->{g}}}}elsif($kind eq 'look-alike'){next if length $w<3;@c=grep{$f{$_}{g} ne $q->{g}&&abs(length($_)-length $w)<3&&substr($f{$_}{m},0,1) eq substr($q->{m},0,1)&&alike($w,$_)}@kn}else{my $e=$gl{$q->{g}} or next;@c=grep{my $z=$by{$q->{m}}{$_};$z ne $q->{g}&&!alike($w,$_)&&grep{$e->{$_}}keys %{$gl{$z}||{}}}keys %{$by{$q->{m}}}}
  next unless @c;@c=sort @c;my $z=$c[rand @c];$busy{"$v $_"}=1 for $i-1..$i+1;push @{$u{$v}},{a=>$w,b=>$z,p=>$i,k=>'decoy',c=>$kind,w=>''};$made++;$dk{$kind}++;last TRY}}
# Daniel: Theodotion printed, the old Greek as the variant
my(@d,%dan);{my @bk=tf('book');my @ch=tf('chapter');my @vs=tf('verse');my @lx=tf('lex_utf8');for(0..$#lw){next unless $bk[$_]=~/^Dan(Th)?$/;push @{$dan{$bk[$_]}{"$ch[$_]:$vs[$_]"}},[$lw[$_],nf($lw[$_]),$lx[$_]]}}
# Greek Daniel numbers its verses differently: 3:91-97 is Aramaic 3:24-30, 4:1-3 is 3:31-33, and 4:4 on runs three ahead
sub mtref {my($ch,$v)=@_;return $ch==3&&$v>=24?($v>=91&&$v<=97?"3:".($v-67):"none"):$ch==4?($v<=3?"3:".($v+30):"4:".($v-3)):"$ch:$v"}
my %mt;open my $m,"<","$W/mt.txt" or die;while(<$m>){chomp;my($ch,$v,$t)=split /\|/;$mt{"$ch:$v"}=$t}
for my $k(sort{my($a1,$a2)=split /:/,$a;my($b1,$b2)=split /:/,$b;$a1<=>$b1||$a2<=>$b2}keys %{$dan{DanTh}}){my($ch,$v)=split /:/,$k;next unless $ch=~/^[2-7]$/&&$v=~/^\d+$/&&($ch>2||$v>4)&&$mt{mtref($ch,$v)}&&$dan{Dan}{$k};my($A,$B)=($dan{DanTh}{$k},$dan{Dan}{$k});my @d2;my($n,$q)=(scalar @$A,scalar @$B);$d2[$_][0]=-$_ for 0..$n;$d2[0][$_]=-$_ for 0..$q;
 my $e=sub{my($x,$y)=@_;$x->[1] eq $y->[1]?2:$x->[2] eq $y->[2]?1:-.6};for my $x(1..$n){for my $y(1..$q){$d2[$x][$y]=max($d2[$x-1][$y-1]+$e->($A->[$x-1],$B->[$y-1]),$d2[$x-1][$y]-1,$d2[$x][$y-1]-1)}}
 my($x,$y)=($n,$q);my @al;while($x||$y){if($x&&$y&&abs($d2[$x][$y]-$d2[$x-1][$y-1]-$e->($A->[$x-1],$B->[$y-1]))<1e-6){$x--;$y--;unshift @al,[$x,$y];next}if($x&&abs($d2[$x][$y]-$d2[$x-1][$y]+1)<1e-6){unshift @al,[--$x,undef];next}unshift @al,[undef,--$y]}
 my @r;my $ok=sub{my $z=$al[$_[0]]||return 1;defined $z->[0]&&defined $z->[1]&&$e->($A->[$z->[0]],$B->[$z->[1]])>0};for my $i(0..$#al){my $z=$al[$i];next unless defined $z->[0]&&defined $z->[1];my($s,$t)=($A->[$z->[0]],$B->[$z->[1]]);next if $s->[1] eq $t->[1]||$art{$s->[1]}||$art{$t->[1]};next unless $ok->($i-1)&&$ok->($i+1);push @r,{a=>$s->[1],b=>$t->[1],p=>$z->[0],k=>'daniel',c=>$s->[2] eq $t->[2]?'same word':alike($s->[1],$t->[1])?'look-alike':'other word',w=>''}}
 push @d,["Dan $k",join(' ',map{$_->[0]}@$A),$mt{mtref($ch,$v)},\@r] if @r}
# blocks of verses in order, about 45 readings each
my(@bl,$cur);open my $key,'>',"$W/key.tsv";my $id=0;my $n=0;my $end=sub{push @bl,$cur if $cur;$cur='';$n=0};$cur='';
my $emit=sub{my($name,$gk,$syr,$rs)=@_;my @w=split / /,$gk;$cur.="\n== $name\nGreek: $gk\n$syr";for my $v(sort{$a->{p}<=>$b->{p}||$a->{b} cmp $b->{b}}@$rs){$id++;my $at=int($v->{p});my $t=($v->{c}||"") eq "whole verse"?"leaves out the whole verse":$v->{a} eq ''?"adds: $v->{b} (".($v->{p}<0?'at the start':"after word ".($at+1)." $w[$at]").')':$v->{b} eq ''?"leaves out: $v->{a} (word ".($at+1).')':"$v->{a} (word ".($at+1).") > $v->{b}";$cur.="$id. $t\n";$n++;print $key join("\t",$id,$name,$v->{k},$v->{c},$v->{a},$v->{b},$v->{w},scalar(@bl)+1),"\n"}$end->() if $n>=45};
my $pb=0;for my $r(@rf){next unless $u{$r};$end->() if $r>>8!=$pb&&$n>=38;$pb=$r>>8;my $lat=(($r>>16)==61||($r>>16)>=63&&($r>>16)!=62);my $y=($lat?'Later Syriac: ':'Peshitta: ').(@{$p{$r}||[]}?"@{$p{$r}}":"(nothing)")."\n";$y.=($s{$r}?'Curetonian: ':'Old Syriac: ')."$c{$r}\n" if $c{$r};$y.="Sinaitic: $s{$r}\n" if $s{$r};$emit->(nm($r),"@{$g{$r}}",$y,$u{$r})}$end->();
my $real=@bl;$emit->($_->[0],$_->[1],"Aramaic: $_->[2]\n",$_->[3]) for @d;$end->();
mkdir "$W/b";for(0..$#bl){open my $o,'>',"$W/b/".($_+1) or die;print $o $bl[$_]}
print "$_\t$why{$_}\n" for sort keys %why;print "decoys $made: ",join(', ',map{"$_ $dk{$_}"}sort keys %dk),"\nreadings in packet $id; blocks: New Testament $real, Daniel ",@bl-$real,"\n";
