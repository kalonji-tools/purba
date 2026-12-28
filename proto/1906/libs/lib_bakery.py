import django
from django.conf import settings

settings.configure()
django.setup()

import model_bakery.random_gen as random_gen
