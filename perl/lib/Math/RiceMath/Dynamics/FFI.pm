package Math::RiceMath::Dynamics::FFI;
use 5.020;
use strict;
use warnings;
{

    package Math::RiceMath::Dynamics::FFI::System;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records live in the assigned internal module.
    use 5.020;
    use strict;
    use warnings;
    use FFI::Platypus::Record;
    record_layout_1( 'double' => 'omega', 'double' => 'zeta' );

    package Math::RiceMath::Dynamics::FFI::System32;    ## no critic (Modules::ProhibitMultiplePackages) -- Precision-specific ABI record.
    use FFI::Platypus::Record;
    record_layout_1( 'float' => 'omega', 'float' => 'zeta' );

    package Math::RiceMath::Dynamics::FFI::Detail;      ## no critic (Modules::ProhibitMultiplePackages) -- Caller-owned ABI error record.
    use FFI::Platypus::Record;
    record_layout_1(
        'sint32'      => 'code',
        'uint32'      => 'set',
        'uint64'      => 'expected',
        'uint64'      => 'found',
        'uint64'      => 'index',
        'double'      => 'expected_value',
        'double'      => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason'
    );
}
use FFI::Platypus;
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use File::Basename        qw(dirname);
use File::Spec;
use Cwd qw(abs_path);
use Math::RiceMath::Dynamics::Error;
my $ffi;

sub library {
    return $ffi if $ffi;
    my $root = dirname( dirname( dirname( dirname( dirname( dirname( abs_path(__FILE__) ) ) ) ) ) );
    my $ext  = $^O eq 'darwin' ? 'dylib' : 'so';
    my $fallback
        = File::Spec->catfile( $root, 'target', 'release', "libricemath_dynamics_capi.$ext" );
    my $path = $ENV{RICEMATH_DYNAMICS_LIB} // $fallback;
    Math::RiceMath::Dynamics::Error::LibraryNotFound->throw(
        message => "Library not found: RICEMATH_DYNAMICS_LIB=$path; repository library=$fallback" )
        if !-f $path;
    $ffi = FFI::Platypus->new( api => 2 );
    $ffi->lib($path);
    return $ffi;
}

sub marshal {
    my ( $wire, $v, $size, $pack, $single ) = @_;
    my ( @call, @buffers, @copy );
    for my $token ( @{$wire} ) {
        my ( $key, $shape ) = split /:/xms, $token;
        if ($shape) {
            my $array = $v->{$key};
            Math::RiceMath::Dynamics::Error::InvalidInput->throw(
                message => "$key: buffer too short",
                field   => $key,
                reason  => 'too short'
            ) if defined $array && @{$array} < $size->{$shape};
            push @buffers, defined $array ? pack( $pack, @{$array}, 0 )             : undef;
            push @call,    defined $array ? ( scalar_to_buffer( $buffers[-1] ) )[0] : undef;
            push @copy,    [ $array, $#buffers ] if defined $array;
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

sub binding {
    my ( $name, $args, $wire, $fields, $single ) = @_;
    my @args  = split /[ ]/xms, $args;
    my @wire  = split /[ ]/xms, $wire;
    my $real  = $single ? 'float' : 'double';
    my $pack  = $single ? 'f*'    : 'd*';
    my @types = map {
              /[:#]/xms || $_ eq 'sys' ? 'opaque'
            : $_ eq 'n'                ? 'size_t'
            : $_ eq 'cycles'           ? 'uint32'
            : $real
    } @wire;
    for my $i ( 0 .. $#wire ) { $types[$i] = 'size_t' if $wire[$i] =~ /^\#/xms }
    my $helper = $name =~ /_work_len\z/xms;
    push @types, 'record(Math::RiceMath::Dynamics::FFI::Detail)*' if !$helper;
    my $native;
    return sub {
        $native
            //= library()->function( "rm_dynamics_$name", \@types, $helper ? 'size_t' : 'sint32' );
        my %v;
        @v{@args} = @_;
        if ( $v{matrices} ) {
            @v{qw(m c k)} = @{ $v{matrices} }{qw(m c k)};
            @v{qw(u0 v0)} = @{ $v{init} };
        }
        my $n    = $v{n} // 0;
        my %size = (
            n       => $n,
            nn      => $n * $n,
            modes   => 3 * $n * $n,
            mdof    => 2 * $n * $n + 2 * $n,
            pair    => 2,
            p       => scalar @{ $v{p}       // [] },
            ag      => scalar @{ $v{ag}      // [] },
            periods => scalar @{ $v{periods} // [] }
        );
        $size{p3}       = 3 * $size{p};
        $size{p4}       = 4 * $size{p};
        $size{ag4}      = 4 * $size{ag};
        $size{periods2} = 2 * $size{periods};
        my @fields = split /[ ]/xms, $fields;
        $size{result} = scalar @fields;
        $v{result}    = [ (0) x @fields ];
        my ( $call, $buffers, $copy ) = marshal( \@wire, \%v, \%size, $pack, $single );
        return $native->call( @{$call} ) if $helper;
        my $detail = Math::RiceMath::Dynamics::FFI::Detail->new;
        my $status = $native->call( @{$call}, $detail );

        for my $item ( @{$copy} ) {
            my ( $array, $i ) = @{$item};
            my @values = unpack( $pack, $buffers->[$i] );
            @{$array} = @values[ 0 .. $#{$array} ];
        }
        Math::RiceMath::Dynamics::Error->from_detail($detail) if $status;
        return                                                if !@fields;
        return $v{result}[0]                                  if $fields eq 'value';
        my %result;
        @result{@fields} = @{ $v{result} };
        return \%result;
    };
}
1;
__END__
=head1 NAME

Math::RiceMath::Dynamics::FFI - Internal C library loader and records

=head1 DESCRIPTION

Internal table binding and caller-buffer marshalling. The loader uses
RICEMATH_DYNAMICS_LIB when set, otherwise the repository release library.
System and error-detail records follow the C header field order and types.

=cut
