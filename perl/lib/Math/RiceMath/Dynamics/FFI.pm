#<<<
package Math::RiceMath::Dynamics::FFI;
use 5.020;
use strict;
use warnings;
{
    package Math::RiceMath::Dynamics::FFI::System;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records live in the assigned internal module.
    use FFI::Platypus::Record;
    record_layout_1( 'double' => 'omega', 'double' => 'zeta' );
    package Math::RiceMath::Dynamics::FFI::System32;    ## no critic (Modules::ProhibitMultiplePackages) -- Precision-specific ABI record.
    use FFI::Platypus::Record;
    record_layout_1( 'float' => 'omega', 'float' => 'zeta' );
    package Math::RiceMath::Dynamics::FFI::Detail;      ## no critic (Modules::ProhibitMultiplePackages) -- Caller-owned ABI error record.
    use FFI::Platypus::Record;
    record_layout_1(split /[ ]/xms, 'sint32 code uint32 set uint64 expected uint64 found '
        . 'uint64 index double expected_value double found_value string(32) field string(128) reason');

}
use FFI::Platypus;
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use File::Basename        qw(dirname);
use Cwd qw(abs_path);
use Config ();
use Carp qw(carp croak);
use Scalar::Util qw(blessed);
use Math::RiceMath::Dynamics::Error; my $ffi;
my $releases = 'https://github.com/ricemath/ricemath-dynamics/releases';
sub library_names {
    my ($os) = @_;
    $os //= $^O;
    return ( 'ricemath_dynamics_capi.dll', 'libricemath_dynamics_capi.dll' ) if $os eq 'MSWin32';
    return ('libricemath_dynamics_capi.dylib')                                if $os eq 'darwin';
    return ('libricemath_dynamics_capi.so');
}
sub _not_found {
    my ($detail) = @_;
    my $name = join q{ or }, library_names();
    return Math::RiceMath::Dynamics::Error::LibraryNotFound->throw(
        message => "Library not found: set RICEMATH_DYNAMICS_LIB to $name ($detail); "
            . "prebuilt archives: $releases" );
}
sub _first_in {
    my ( $dirs, @names ) = @_;
    for my $dir ( grep { defined && length } @{$dirs} ) {
        for my $name (@names) {
            return "$dir/$name" if -f "$dir/$name";
        }
    }
    return;
}
sub _optional_paths {
    my @found;
    my $alien = eval { require Alien::RiceMath; [ Alien::RiceMath->dynamic_libs ] };
    push @found, grep { -f } @{ $alien // [] };
    my $check = eval { require FFI::CheckLib; [ FFI::CheckLib::find_lib( lib => 'ricemath_dynamics_capi' ) ] };
    push @found, grep { -f } @{ $check // [] };
    return @found;
}
sub find_library {
    my ($root) = @_;
    my @names = library_names();
    my $env = $ENV{RICEMATH_DYNAMICS_LIB};
    if ( defined $env && length $env ) {
        return $env if -f $env;
        _not_found("RICEMATH_DYNAMICS_LIB=$env does not exist");
    }
    my @alien = _optional_paths();
    return $alien[0] if @alien;
    my @share = map { "$_/auto/share/dist/Math-RiceMath-Dynamics" } grep { !ref } @INC;
    my $hit = _first_in( \@share, @names );
    return $hit if defined $hit;
    my @dirs = map { split /\Q$Config::Config{path_sep}\E/xms, $ENV{$_} // q{} }
        $^O eq 'MSWin32' ? qw(LD_LIBRARY_PATH PATH) : qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH);
    push @dirs, qw(/usr/local/lib /usr/lib /opt/homebrew/lib);
    $hit = _first_in( \@dirs, @names );
    return $hit if defined $hit;
    $root //= abs_path( dirname(__FILE__) . '/../../../../..' );
    $hit = _first_in( ["$root/target/release"], @names ) if defined $root;
    return $hit if defined $hit;
    return _not_found("searched share-dir, system paths and target/release");
}
sub library {
    return $ffi if $ffi;
    my $path = find_library();
    $ffi = FFI::Platypus->new( api => 2 );
    $ffi->lib($path);
    return $ffi;
}
sub marshal {
    my ( $wire, $v, $size, $pack, $single ) = @_; my ( @call, @buffers, @copy );
    for my $token ( @{$wire} ) {
        my ( $key, $shape ) = split /:/xms, $token; my $write = $key =~ s/^\+//xms;
        if ($shape) {
            my $array = $v->{$key};
            Math::RiceMath::Dynamics::Error->from_detail(
                Math::RiceMath::Dynamics::FFI::Detail->new({code=>1+256*(@call+1),
                    field=>$key, reason=>'too short', set=>3,
                    expected=>$size->{$shape}, found=>scalar @{$array}})) if defined $array && @{$array} < $size->{$shape};
            push @buffers, defined $array ? pack( $pack, @{$array}, 0 )             : undef;
            push @call,    defined $array ? ( scalar_to_buffer( $buffers[-1] ) )[0] : undef;
            push @copy, [ $array, $#buffers, $key ] if defined $array && $write;
        }
        elsif ( $key eq 'sys' ) {
            my $class = __PACKAGE__ . ( $single ? '::System32' : '::System' );
            push @buffers, defined $v->{sys} ? $class->new( $v->{sys} )                     : undef;
            push @call,    defined $v->{sys} ? ( scalar_to_buffer( ${ $buffers[-1] } ) )[0] : undef;
        }
        elsif ( $key =~ /^\#(.*)/xms ) { push @call, scalar @{ $v->{$1} // [] } }
        else                           { push @call, $v->{$key} }
    }
    return ( \@call, \@buffers, \@copy );
}

# A record { value => ..., std_dev => ... } is looked for only after the plain path found a reference.
sub is_record {
    my ($x) = @_;
    my $class = ref $x;
    return 0 if !$class;
    if ( blessed $x ) {
        croak 'an Uncertain object of the RiceMath uncertain library is not accepted: its correlations would be lost; give { value => ..., std_dev => ... } records and the gradient'
            if $class =~ /Uncertain/xms;
        return 0;
    }
    return $class eq 'HASH' ? 1 : 0;
}
sub has_record {
    my ( $sys_at, @in ) = @_;
    for my $i ( 0 .. $#in ) {
        my $x = $in[$i];
        next if !ref $x;
        if ( defined $sys_at && $i == $sys_at ) {
            next if ref $x ne 'HASH';
            return 1 if grep { is_record( $x->{$_} ) } qw(omega zeta);
            next;
        }
        return 1 if is_record($x);
    }
    return 0;
}
sub measured {
    my ( $label, $x ) = @_;
    return ( $x, 0 ) if !is_record($x);
    croak "$label: a record has the numbers value and std_dev"
        if !defined $x->{value} || !defined $x->{std_dev} || ref $x->{value} || ref $x->{std_dev};
    return ( $x->{value}, $x->{std_dev} );
}
sub uncertain_call {
    my ( $name, $args, $fields, $single, @in ) = @_;
    my @names = split /[ ]/xms, $args;
    croak "$name needs " . scalar(@names) . ' arguments' if @in != @names;
    my ( @val, @dev, @label, @extra );
    for my $i ( 0 .. $#names ) {
        my $key = $names[$i];
        if ( $key eq 'sys' ) {
            croak "$name: sys is a record with omega and zeta" if ref $in[$i] ne 'HASH';
            for my $part (qw(omega zeta)) {
                my ( $v, $d ) = measured( $part, $in[$i]{$part} );
                push @val, $v; push @dev, $d; push @label, $part;
            }
        }
        elsif ( $key eq 'cycles' ) {
            croak "$name: cycles is an exact input: give a number" if ref $in[$i];
            push @extra, $in[$i];
        }
        else {
            my ( $v, $d ) = measured( $key, $in[$i] );
            push @val, $v; push @dev, $d; push @label, $key;
        }
    }
    my @out = split /[ ]/xms, $fields;
    my ( $inputs, $outputs ) = ( scalar @val, scalar @out );
    my $pack = $single ? 'f*' : 'd*';
    my $cname = $name . ( $single ? '_f32' : q{} );
    my $vbuf = pack $pack, @val, 0;
    my $dbuf = pack $pack, @dev, 0;
    my $obuf = pack $pack, (0) x ( $outputs + 1 );
    my $sbuf = pack $pack, (0) x ( $outputs + 1 );
    my $nbuf = pack 'l*', (0) x ( $outputs + 1 );
    my $gbuf = pack $pack, (0) x ( $outputs * $inputs + 1 );
    my $real = 'opaque';
    my @types = ( ($real) x 7, ( @extra ? 'uint32' : () ), 'record(Math::RiceMath::Dynamics::FFI::Detail)*' );
    my $native = library()->function( "rm_dynamics_${cname}_propagate", \@types, 'sint32' );
    my $detail = Math::RiceMath::Dynamics::FFI::Detail->new;
    my @ptr = map { ( scalar_to_buffer($_) )[0] } ( $vbuf, $dbuf );
    my $status = $native->call( @ptr, undef, ( map { ( scalar_to_buffer($_) )[0] } ( $obuf, $sbuf, $nbuf, $gbuf ) ), @extra, $detail );
    Math::RiceMath::Dynamics::Error->from_detail($detail) if $status;
    my @value = unpack $pack, $obuf;
    my @sd    = unpack $pack, $sbuf;
    my @note  = unpack 'l*', $nbuf;
    my @grad  = unpack $pack, $gbuf;
    my ( %result, @warnings, %unavailable );
    for my $k ( 0 .. $outputs - 1 ) {
        my $kind = $note[$k] & 255;
        my $input = $label[ ( $note[$k] >> 8 ) - 1 ] // q{};
        if ( $kind == 2 ) {
            $unavailable{ $out[$k] } = "unavailable: $input";
            $result{ $out[$k] } = undef;
            next;
        }
        push @warnings, { kind => 'near_limit', input => $input, output => $out[$k] } if $kind == 1;
        $result{ $out[$k] } = { value => $value[$k], std_dev => $sd[$k],
            gradient => [ @grad[ $k * $inputs .. $k * $inputs + $inputs - 1 ] ] };
    }
    carp "ricemath dynamics $name: near_limit: $_->{input} (output $_->{output})" for @warnings;
    my %extras = ( warnings => \@warnings, unavailable => \%unavailable );
    return { %{ $result{ $out[0] } }, %extras } if $fields eq 'value';
    return { %result, %extras };
}
sub spread_groups {
    my ($v) = @_;
    if ( $v->{matrices} ) {
        @{$v}{qw(m c k)} = @{ $v->{matrices} }{qw(m c k)};
        @{$v}{qw(u0 v0)} = @{ $v->{init} };
    }
    if ( $v->{basis} ) {
        @{$v}{qw(omega2 phi n gamma)} = @{ $v->{basis} }{qw(omega2 phi n gamma)};
    }
    return;
}
sub binding {
    my ( $name, $args, $wire, $fields, $single ) = @_; my @args   = split /[ ]/xms, $args;
    my @wire   = split /[ ]/xms, $wire;
    my ($real, $pack) = $single ? ('float','f*') : ('double','d*');
    my %type   = ( sys => 'opaque', n => 'size_t', dof => 'size_t', cycles => 'uint32' );
    my @types  = map { /^\#/xms ? 'size_t' : /:/xms ? 'opaque' : $type{$_} // $real } @wire;
    my $helper = $name =~ /_work_len\z/xms;
    my $scalar_only = !$helper && !grep { !/\A[+]result:result\z/xms && /[:#]/xms } @wire;
    my ($sys_at) = grep { $args[$_] eq 'sys' } 0 .. $#args;
    ( my $base = $name ) =~ s/_f32\z//xms;
    push @types, 'record(Math::RiceMath::Dynamics::FFI::Detail)*' if !$helper; my $native;
    return sub {
        return uncertain_call( $base, $args, $fields, $single, @_ ) if $scalar_only && has_record( $sys_at, @_ );
        $native
            //= library()->function( "rm_dynamics_$name", \@types, $helper ? 'size_t' : 'sint32' );
        my %v;
        @v{@args} = @_;
        spread_groups( \%v );
        my $n    = $v{n} // 0;
        my %size = (n=>$n, nn=>$n*$n, modes=>3*$n*$n, mdof=>2*$n*$n+2*$n, pair=>2, n2=>2*$n);
        for my $key (qw(p ag periods r omega)) {
            $size{$key} = ref $v{$key} eq 'ARRAY' ? scalar @{ $v{$key} } : 0;
        }
        $size{p3}       = 3 * $size{p};
        $size{p4}       = 4 * $size{p};
        $size{ag3}      = 3 * $size{ag};
        $size{periods3} = 3 * $size{periods};
        $size{ag4}      = 4 * $size{ag};
        $size{periods2} = 2 * $size{periods}; my @fields = split /[ ]/xms, $fields;
        $size{result} = scalar @fields;
        $v{result}    = [ (0) x @fields ];
        my ( $call, $buffers, $copy ) = marshal( \@wire, \%v, \%size, $pack, $single );
        return $native->call( @{$call} ) if $helper;
        my $detail = Math::RiceMath::Dynamics::FFI::Detail->new;
        my $status = $native->call( @{$call}, $detail );
        for my $item ( @{$copy} ) {
            my ( $array, $i, $key ) = @{$item};
            next if $status && $key ne 'work' && $name !~ /(?:input_energy|response|constant_ductility)_spectrum/xms;
            my @values = unpack( $pack, $buffers->[$i] );
            @{$array} = @values[ 0 .. $#{$array} ];
        }
        Math::RiceMath::Dynamics::Error->from_detail($detail) if $status;
        return                                                if !@fields;
        return $v{result}[0]                                  if $fields eq 'value'; my %result;
        @result{@fields} = @{ $v{result} };
        return \%result;
    };
}
1;
#>>>
__END__
=head1 NAME

Math::RiceMath::Dynamics::FFI - Internal C library loader and records

=cut
