function test_pkg()
    % TEST_PKG Build and load an isolated Octave package, without source paths.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    error('test_pkg holds test blocks only; run it through run_tests.m');
end

%!function restore_pkg(work, prefix, arch, list, old_path)
%!  installed = pkg('list');
%!  for k = 1:numel(installed)
%!    if strcmp(installed{k}.name, 'ricemath-dynamics')
%!      pkg('unload', 'ricemath-dynamics');
%!      pkg('uninstall', '-local', 'ricemath-dynamics');
%!    end
%!  end
%!  pkg('local_list', list);
%!  pkg('prefix', prefix, arch);
%!  path(old_path);
%!  confirm_recursive_rmdir(false, 'local');
%!  rmdir(work, 's');
%!endfunction

%!test
%! if isempty(getenv('RICEMATH_PKG_TEST_CHILD'))
%!   work = tempname();
%!   mkdir(work);
%!   cleanup = onCleanup(@() rmdir(work, 's'));
%!   config = fullfile(work, 'config');
%!   mkdir(config);
%!   entries = strsplit(path(), pathsep());
%!   entries = cellfun(@canonicalize_file_name, entries, 'UniformOutput', false);
%!   child_path = strjoin(entries, pathsep());
%!   expression = sprintf("path('%s'); [p,n] = test('test_pkg','verbose'); assert(p,n);", ...
%!                        strrep(child_path, "'", "''"));
%!   command = sprintf(['XDG_CONFIG_HOME="%s" RICEMATH_PKG_TEST_CHILD=1 ' ...
%!                      'octave --no-gui --no-window-system --norc --quiet --eval "%s"'], ...
%!                     config, strrep(expression, '"', '\"'));
%!   [status, output] = system(command);
%!   assert(status == 0, output);
%! else
%!   here = fileparts(which('run_tests'));
%!   root = fileparts(here);
%!   old_path = path();
%!   entries = strsplit(old_path, pathsep());
%!   entries = cellfun(@canonicalize_file_name, entries, 'UniformOutput', false);
%!   path(strjoin(entries, pathsep()));
%!   addpath(fullfile(root, 'pkg'));
%!   mex_file = which('ricemath_dynamics_mex');
%!   assert(~isempty(mex_file));
%!   work = tempname();
%!   mkdir(work);
%!   prefix = fullfile(work, 'prefix');
%!   mkdir(prefix);
%!   [old_prefix, old_arch] = pkg('prefix');
%!   old_list = pkg('local_list');
%!   pkg('prefix', prefix, prefix);
%!   pkg('local_list', fullfile(work, 'octave_packages'));
%!   cleanup = onCleanup(@() restore_pkg(work, old_prefix, old_arch, old_list, old_path));
%!   before = dir(root);
%!   cargo = fileread(fullfile(fileparts(root), 'Cargo.toml'));
%!   version = regexp(cargo, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%!   desc = fileread(fullfile(root, 'pkg', 'DESCRIPTION'));
%!   assert(~isempty(strfind(desc, ['Version: ' version{1}])));
%!   tarball = build_pkg(fullfile(work, 'out'), mex_file);
%!   assert(exist(tarball, 'file') == 2);
%!   assert(dir(root), before, 'builder changed the source directory');
%!   assert(numel(dir(fullfile(work, 'out'))), 3, 'staging files remain');
%!   unpacked = fullfile(work, 'unpacked');
%!   mkdir(unpacked);
%!   untar(tarball, unpacked);
%!   stage = fullfile(unpacked, ['ricemath-dynamics-' version{1}]);
%!   for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
%!     assert(fileread(fullfile(stage, license{1})), ...
%!            fileread(fullfile(fileparts(root), license{1})));
%!   end
%!   index = fileread(fullfile(stage, 'INDEX'));
%!   names = ricemath_dynamics_call('functions');
%!   for k = 1:numel(names)
%!     assert(~isempty(strfind(index, ['ricemath.dynamics.' names{k}])));
%!   end
%!   rmpath(fullfile(root, 'src'), fullfile(root, 'generated'), fileparts(mex_file));
%!   clear ricemath_dynamics_mex ricemath_dynamics_call;
%!   pkg('install', '-local', tarball);
%!   pkg('load', 'ricemath-dynamics');
%!   assert(strncmp(which('ricemath_dynamics_mex'), prefix, numel(prefix)));
%!   wrapper = which('ricemath.dynamics.resonance_peak');
%!   assert(strncmp(wrapper, prefix, numel(prefix)));
%!   out = ricemath.dynamics.resonance_peak(0.1);
%!   assert(size(out), [1 2]);
%!   assert(isa(out, 'double'));
%!   clear cleanup;
%!   assert(pkg('local_list'), old_list);
%!   assert(pkg('prefix'), old_prefix);
%!   assert(path(), old_path);
%!   assert(~isfolder(work));
%! end
