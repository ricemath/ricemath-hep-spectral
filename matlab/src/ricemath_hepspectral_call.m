function varargout = ricemath_hepspectral_call(name, varargin)
    % RICEMATH_HEPSPECTRAL_CALL Call one C export through the MEX gateway.
    %   out = ricemath_hepspectral_call(name, arg1, arg2, ...)
    %
    %   Checks that each argument is a real numeric array. A single argument
    %   selects the _f32 export. A function handle (a callback) is replaced by a
    %   guarded handle: an error in the user function is kept, the C library
    %   gets NaN, and the error is thrown again, unchanged, after the C call.
    %   The gateway applies the C library; this file does no arithmetic.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    use_single = false;
    callback = false;
    for k = 1:numel(varargin)
        a = varargin{k};
        if isa(a, 'function_handle')
            callback = true;
            continue
        end
        if ~(isnumeric(a) || islogical(a)) || ~isreal(a)
            error('ricemath:hepspectral:invalid', 'argument %d must be a real numeric array', k);
        end
        use_single = use_single || isa(a, 'single');
        varargin{k} = full(double(a));
    end
    if use_single
        name = [name '_f32'];
    end
    count = max(nargout, 1);
    if ~callback
        [varargout{1:count}] = ricemath_hepspectral_mex(name, varargin{:});
        return
    end
    kind = 'phi';
    if strncmp(name, 'transverse_momentum', 19)
        kind = 'real';
    end
    ricemath_hepspectral_guard('clear');
    varargin{1} = ricemath_hepspectral_guard('make', varargin{1}, kind);
    try
        [varargout{1:count}] = ricemath_hepspectral_mex(name, varargin{:});
    catch merr
        kept = ricemath_hepspectral_guard('take');
        if ~isempty(kept)
            rethrow(kept);
        end
        rethrow(merr);
    end
    kept = ricemath_hepspectral_guard('take');
    if ~isempty(kept)
        rethrow(kept);
    end
end
