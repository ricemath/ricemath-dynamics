function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG Build the Octave package tarball ricemath-dynamics-<version>.tar.gz.
    %   tarball = build_pkg(out_dir, mex_file) copies the sources, the generated wrappers, the
    %   MEX file, DESCRIPTION, an INDEX and both licence files into a staging folder under
    %   out_dir and writes the tarball in out_dir. It writes nothing into the source tree.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = fileparts(fileparts(here));
    desc = fileread(fullfile(here, 'DESCRIPTION'));
    version = regexp(desc, 'Version:\s*(\S+)', 'tokens', 'once'){1};
    name = ['ricemath-dynamics-' version];
    stage = fullfile(out_dir, name);
    inst = fullfile(stage, 'inst');
    mkdir(out_dir);
    mkdir(stage);
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(here, 'DESCRIPTION'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), stage);
    copyfile(fullfile(root, 'LICENSE-APACHE'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    [status, listing] = system(['python3 -I "' fullfile(root, 'tools', 'matlab', 'gen_mex.py') ...
                                '" --list']);
    if status ~= 0
        error('build_pkg:list', 'gen_mex.py --list failed: %s', listing);
    end
    names = strsplit(strtrim(listing), "\n");
    fid = fopen(fullfile(stage, 'INDEX'), 'w');
    fprintf(fid, 'ricemath-dynamics >> Linear structural dynamics\nricemath.dynamics\n');
    fprintf(fid, '  %s\n', names{:});
    fclose(fid);
    tarball = fullfile(out_dir, [name '.tar.gz']);
    here_dir = pwd();
    back = onCleanup(@() cd(here_dir));
    cd(out_dir);
    tar([name '.tar'], name);
    gzip([name '.tar']);
    delete([name '.tar']);
    delete_dir(stage);
end

function delete_dir(path)
    confirm_recursive_rmdir(false, 'local');
    rmdir(path, 's');
end
