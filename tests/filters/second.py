import warnings

import meets

warnings.filterwarnings("ignore", message="hidden by a thread, second")
meets.second_began.set()
meets.meet(meets.first_ended)
warnings.warn("hidden by a thread, second", UserWarning, stacklevel=1)
