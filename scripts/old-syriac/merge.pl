#!/usr/bin/env perl
# Merge several OCR text layers of one printed Syriac edition into a single
# word list with a confidence class per word.
#
#   merge.pl FORMS PESHITTA CROSS:FILE:FROM-TO LAYER:FILE:FROM-TO,FROM-TO,... ...
#
# FORMS     one known Syriac word form per line (consonants only)
# PESHITTA  chapter|verse|word lines for the same passage: gives the reading
#           order of the lines and the verse numbers, never a reading
# CROSS     an independent print of the same manuscript (Burkitt), a witness
# LAYER     the text layers of the edition being transcribed (Lewis); one
#           line range per printed page, in reading order, the same pages
#           for every layer
#
# Output: verse, word, class (A B C), votes, known, cross word, Peshitta word,
# other readings.
use strict; use warnings; use utf8; use open qw(:std :utf8);
my($forms,$pesh,@specs)=@ARGV;
sub slurp_range{ my($f,$a,$b)=@_; open my $h,'<:utf8',$f or die "$f: $!"; my @l; while(<$h>){ push @l,$_ if $.>=$a && $.<=$b } @l }
sub toks{ my($line)=@_; $line=~s/[\x{200E}\x{200F}]//g; my @t;
  for my $w (split /\s+/,$line){ next if $w eq '';
    if($w=~/[\x{0710}-\x{072C}]/){ (my $s=$w)=~s/[^\x{0710}-\x{072C}]//g; push @t,$s if length $s; }
    elsif($w=~/[A-Za-z]{2,}/){ push @t,'?' } }
  @t }
sub is_main{ my($l)=@_; return 0 if $l=~/\p{Greek}{3,}/ || $l=~/\b(om|cf|Cod|Pesh|Diat|idem|fam)\b/;
  my @t=toks($l); my $s=grep {$_ ne '?'} @t; return 0 if $s<2; return 1 if $l=~/[|¦]/; return 0 if $s<4; return $s>=0.6*@t }
sub ed{ my($a,$b)=@_; return 0 if $a eq $b; my @p=(0..length $b);
  for my $i(1..length $a){ my @c=($i); for my $j(1..length $b){
    my $s=$p[$j-1]+(substr($a,$i-1,1) ne substr($b,$j-1,1)); my $m=$p[$j]+1; $m=$c[$j-1]+1 if $c[$j-1]+1<$m; $m=$s if $s<$m; $c[$j]=$m } @p=@c } $p[-1] }
sub sim{ my($a,$b)=@_; return 2 if $a eq $b; return -1 if $a eq '?'||$b eq '?'; my $d=ed($a,$b); my $l=length($a)>length($b)?length($a):length($b);
  return 1 if $d<=1 && $l>=3; return 0 if $d<=2 && $l>=5; return -2 }
sub nw{ my($A,$B)=@_; my($n,$m)=(scalar @$A,scalar @$B); my(@S,@T); $S[0][0]=0;
  for my $i(1..$n){$S[$i][0]=-$i;$T[$i][0]=1} for my $j(1..$m){$S[0][$j]=-$j;$T[0][$j]=2}
  for my $i(1..$n){ for my $j(1..$m){ my $d=$S[$i-1][$j-1]+sim($A->[$i-1],$B->[$j-1]); my $u=$S[$i-1][$j]-1; my $l=$S[$i][$j-1]-1;
    if($d>=$u&&$d>=$l){$S[$i][$j]=$d;$T[$i][$j]=0}elsif($u>=$l){$S[$i][$j]=$u;$T[$i][$j]=1}else{$S[$i][$j]=$l;$T[$i][$j]=2} } }
  my @o; my($i,$j)=($n,$m); while($i>0||$j>0){ my $t=$T[$i][$j]; if($t==0){unshift @o,[$i-1,$j-1];$i--;$j--}elsif($t==1){unshift @o,[$i-1,undef];$i--}else{unshift @o,[undef,$j-1];$j--} } @o }
my %known; { open my $h,'<:utf8',$forms or die; while(<$h>){chomp;$known{$_}=1} }
my (@pw,@pv,%ppos); { open my $h,'<:utf8',$pesh or die; while(<$h>){chomp; my($c,$v,$w)=split /\|/; push @{$ppos{$w}},scalar @pw; push @pw,$w; push @pv,"$c:$v"} }
my(@layers,@cross);
for my $s(@specs){ my($kind,$f,$r)=split /:/,$s; my @pg;
  for my $p(split /,/,$r){ my($a,$b)=split /-/,$p; push @pg,[grep {is_main($_)} slurp_range($f,$a,$b)] }
  if($kind eq "CROSS"){ for my $p(@pg){ push @cross,toks($_) for grep {!/\bS\b/ && !/[\]\[]/} @$p } }
  else { push @layers,[map { [map {[toks($_)]} @$_] } @pg] } }
sub linesim{ my($a,$b)=@_; my %h; $h{$_}++ for grep {$_ ne '?'} @$a; my $c=0; for(grep {$_ ne '?'} @$b){ if($h{$_}){$c++;$h{$_}--} } my $n=@$a>@$b?@$a:@$b; $n? $c/$n:0 }
# page by page, pair up the printed lines of the layers in order
sub gsim{ my($g,$l)=@_; my $b=0; for(@$g){ my $s=linesim($_,$l); $b=$s if $s>$b } $b>0.34 ? 2*$b : -1 }
sub nwl{ my($A,$B)=@_; my($n,$m)=(scalar @$A,scalar @$B); my(@S,@T); $S[0][0]=0;
  for my $i(1..$n){$S[$i][0]=-0.3*$i;$T[$i][0]=1} for my $j(1..$m){$S[0][$j]=-0.3*$j;$T[0][$j]=2}
  for my $i(1..$n){ for my $j(1..$m){ my $d=$S[$i-1][$j-1]+gsim($A->[$i-1],$B->[$j-1]); my $u=$S[$i-1][$j]-0.3; my $l=$S[$i][$j-1]-0.3;
    if($d>=$u&&$d>=$l){$S[$i][$j]=$d;$T[$i][$j]=0}elsif($u>=$l){$S[$i][$j]=$u;$T[$i][$j]=1}else{$S[$i][$j]=$l;$T[$i][$j]=2} } }
  my @o; my($i,$j)=($n,$m); while($i>0||$j>0){ my $t=$T[$i][$j]; if($t==0){unshift @o,[$i-1,$j-1];$i--;$j--}elsif($t==1){unshift @o,[$i-1,undef];$i--}else{unshift @o,[undef,$j-1];$j--} } @o }
my @cl; my $np=@{$layers[0]};
for my $pg(0..$np-1){ my @g=map { [$_] } @{$layers[0][$pg]};
  for my $k(1..$#layers){ my $L=$layers[$k][$pg]||[]; my @n;
    for my $p(nwl(\@g,$L)){ my($i,$j)=@$p;
      if(defined $i && defined $j){ if(gsim($g[$i],$L->[$j])>0){ push @{$g[$i]},$L->[$j]; push @n,$g[$i] } else { push @n,$g[$i],[$L->[$j]] } }
      elsif(defined $i){ push @n,$g[$i] } else { push @n,[$L->[$j]] } }
    @g=@n }
  push @cl,@g }
# consensus of one printed line
sub consensus{ my @m=sort { @$b<=>@$a } @{$_[0]}; my $ref=shift @m; my @cols=map { {c=>[$_],ins=>[]} } @$ref; my @pre;
  for my $o(@m){ my $lasti=-1; for my $p(nw($ref,$o)){ my($i,$j)=@$p; if(defined $i && defined $j){ push @{$cols[$i]{c}},$o->[$j]; $lasti=$i }
      elsif(defined $i){ $lasti=$i } else { if($lasti<0){push @pre,$o->[$j]}else{push @{$cols[$lasti]{ins}},$o->[$j]} } } }
  my @out; my $n=1+@m;
  my $emit_ins=sub{ my %v; $v{$_}++ for grep {$_ ne '?'} @_; for my $w(sort keys %v){ push @out,{w=>$w,votes=>$v{$w},of=>$n,alts=>[],ins=>1} if $v{$w}>=2 || ($known{$w} && length($w)>=3) } };
  $emit_ins->(@pre);
  for my $c(@cols){ my %v; $v{$_}++ for grep {$_ ne '?'} @{$c->{c}};
    if(%v){ my($w)=sort { $v{$b}<=>$v{$a} || ($known{$b}//0)<=>($known{$a}//0) || length($b)<=>length($a) } keys %v;
      push @out,{w=>$w,votes=>$v{$w},of=>$n,alts=>[grep {$_ ne $w} keys %v]} }
    else { push @out,{w=>'?',votes=>0,of=>$n,alts=>[]} }
    $emit_ins->(@{$c->{ins}}) }
  @out }
my @cons=map { consensus($_) } @cl;
# rejoin words the OCR split in two
my @j; for(my $i=0;$i<@cons;$i++){ my $c=$cons[$i];
  if($i<$#cons){ my $n=$cons[$i+1]; my $cat=$c->{w}.$n->{w};
    if($c->{w} ne '?' && $n->{w} ne '?' && $known{$cat} && (!$known{$c->{w}} || !$known{$n->{w}} || length($c->{w})<=1 || length($n->{w})<=1)){
      push @j,{w=>$cat,votes=>($c->{votes}<$n->{votes}?$c->{votes}:$n->{votes}),of=>$c->{of},alts=>[],joined=>1}; $i++; next } }
  push @j,$c }
@cons=@j;
my @cw=map {$_->{w}} @cons;
for my $p(nw(\@cw,\@cross)){ my($i,$j)=@$p; next unless defined $i; $cons[$i]{bk}=defined $j? $cross[$j]:'' }
my $last=$pv[0]; for my $p(nw(\@cw,\@pw)){ my($i,$j)=@$p; $last=$pv[$j] if defined $j; next unless defined $i; $cons[$i]{v}=$last; $cons[$i]{p}=defined $j?$pw[$j]:'' }
for my $c(@cons){ my $bk=$c->{bk}//''; my $w=$c->{w};
  # the independent print settles a word the layers left damaged
  if($bk ne '' && $bk ne $w && $known{$bk} && (!$known{$w} || $c->{votes}<2) && ($w eq '?' || ed($w,$bk)<=2)){ push @{$c->{alts}},$w; $w=$c->{w}=$bk; $c->{fromcross}=1 }
  my $bkok=($bk ne '' && $bk eq $w)?1:0; my $k=$known{$w}?1:0;
  my $cls= $c->{fromcross} ? 'B' : ($c->{votes}>=2 && $bkok) ? 'A' : ($c->{votes}>=2 && $k) ? 'B' : ($bkok && $k) ? 'B' : 'C';
  next if $w eq '?' && $bk eq '';
  print join("\t",$c->{v},$w,$cls,"$c->{votes}/$c->{of}",$k,$bk,($c->{p}//''),join(',',@{$c->{alts}})),"\n" }
