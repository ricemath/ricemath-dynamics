pragma Warnings (Off);
pragma Ada_95;
pragma Source_File_Name (ada_main, Spec_File_Name => "b__test_main.ads");
pragma Source_File_Name (ada_main, Body_File_Name => "b__test_main.adb");
pragma Suppress (Overflow_Check);
with Ada.Exceptions;

package body ada_main is

   E073 : Short_Integer; pragma Import (Ada, E073, "system__os_lib_E");
   E011 : Short_Integer; pragma Import (Ada, E011, "ada__exceptions_E");
   E015 : Short_Integer; pragma Import (Ada, E015, "system__soft_links_E");
   E024 : Short_Integer; pragma Import (Ada, E024, "system__exception_table_E");
   E040 : Short_Integer; pragma Import (Ada, E040, "ada__containers_E");
   E068 : Short_Integer; pragma Import (Ada, E068, "ada__io_exceptions_E");
   E031 : Short_Integer; pragma Import (Ada, E031, "ada__numerics_E");
   E055 : Short_Integer; pragma Import (Ada, E055, "ada__strings_E");
   E057 : Short_Integer; pragma Import (Ada, E057, "ada__strings__maps_E");
   E060 : Short_Integer; pragma Import (Ada, E060, "ada__strings__maps__constants_E");
   E045 : Short_Integer; pragma Import (Ada, E045, "interfaces__c_E");
   E025 : Short_Integer; pragma Import (Ada, E025, "system__exceptions_E");
   E084 : Short_Integer; pragma Import (Ada, E084, "system__object_reader_E");
   E050 : Short_Integer; pragma Import (Ada, E050, "system__dwarf_lines_E");
   E017 : Short_Integer; pragma Import (Ada, E017, "system__soft_links__initialize_E");
   E039 : Short_Integer; pragma Import (Ada, E039, "system__traceback__symbolic_E");
   E243 : Short_Integer; pragma Import (Ada, E243, "ada__assertions_E");
   E123 : Short_Integer; pragma Import (Ada, E123, "ada__strings__utf_encoding_E");
   E109 : Short_Integer; pragma Import (Ada, E109, "ada__tags_E");
   E121 : Short_Integer; pragma Import (Ada, E121, "ada__strings__text_buffers_E");
   E194 : Short_Integer; pragma Import (Ada, E194, "gnat_E");
   E137 : Short_Integer; pragma Import (Ada, E137, "ada__streams_E");
   E145 : Short_Integer; pragma Import (Ada, E145, "system__file_control_block_E");
   E144 : Short_Integer; pragma Import (Ada, E144, "system__finalization_root_E");
   E142 : Short_Integer; pragma Import (Ada, E142, "ada__finalization_E");
   E141 : Short_Integer; pragma Import (Ada, E141, "system__file_io_E");
   E189 : Short_Integer; pragma Import (Ada, E189, "system__storage_pools_E");
   E187 : Short_Integer; pragma Import (Ada, E187, "system__finalization_masters_E");
   E245 : Short_Integer; pragma Import (Ada, E245, "system__storage_pools__subpools_E");
   E239 : Short_Integer; pragma Import (Ada, E239, "ada__strings__unbounded_E");
   E164 : Short_Integer; pragma Import (Ada, E164, "ada__calendar_E");
   E135 : Short_Integer; pragma Import (Ada, E135, "ada__text_io_E");
   E191 : Short_Integer; pragma Import (Ada, E191, "system__pool_global_E");
   E149 : Short_Integer; pragma Import (Ada, E149, "aunit_E");
   E151 : Short_Integer; pragma Import (Ada, E151, "aunit__memory_E");
   E158 : Short_Integer; pragma Import (Ada, E158, "aunit__memory__utils_E");
   E155 : Short_Integer; pragma Import (Ada, E155, "ada_containers__aunit_lists_E");
   E185 : Short_Integer; pragma Import (Ada, E185, "aunit__tests_E");
   E162 : Short_Integer; pragma Import (Ada, E162, "aunit__time_measure_E");
   E160 : Short_Integer; pragma Import (Ada, E160, "aunit__test_results_E");
   E153 : Short_Integer; pragma Import (Ada, E153, "aunit__assertions_E");
   E200 : Short_Integer; pragma Import (Ada, E200, "aunit__test_filters_E");
   E202 : Short_Integer; pragma Import (Ada, E202, "aunit__simple_test_cases_E");
   E197 : Short_Integer; pragma Import (Ada, E197, "aunit__reporter_E");
   E214 : Short_Integer; pragma Import (Ada, E214, "aunit__reporter__text_E");
   E226 : Short_Integer; pragma Import (Ada, E226, "aunit__test_fixtures_E");
   E224 : Short_Integer; pragma Import (Ada, E224, "aunit__test_caller_E");
   E222 : Short_Integer; pragma Import (Ada, E222, "aunit__test_suites_E");
   E220 : Short_Integer; pragma Import (Ada, E220, "aunit__run_E");
   E228 : Short_Integer; pragma Import (Ada, E228, "fixture_reader_E");
   E251 : Short_Integer; pragma Import (Ada, E251, "fixture_replay_E");
   E255 : Short_Integer; pragma Import (Ada, E255, "ricemath_dynamics_counts_E");
   E253 : Short_Integer; pragma Import (Ada, E253, "ricemath_dynamics_E");

   Sec_Default_Sized_Stacks : array (1 .. 1) of aliased System.Secondary_Stack.SS_Stack (System.Parameters.Runtime_Default_Sec_Stack_Size);

   Local_Priority_Specific_Dispatching : constant String := "";
   Local_Interrupt_States : constant String := "";

   Is_Elaborated : Boolean := False;

   procedure finalize_library is
   begin
      E228 := E228 - 1;
      declare
         procedure F1;
         pragma Import (Ada, F1, "fixture_reader__finalize_spec");
      begin
         F1;
      end;
      E222 := E222 - 1;
      declare
         procedure F2;
         pragma Import (Ada, F2, "aunit__test_suites__finalize_spec");
      begin
         F2;
      end;
      E226 := E226 - 1;
      declare
         procedure F3;
         pragma Import (Ada, F3, "aunit__test_fixtures__finalize_spec");
      begin
         F3;
      end;
      E214 := E214 - 1;
      declare
         procedure F4;
         pragma Import (Ada, F4, "aunit__reporter__text__finalize_spec");
      begin
         F4;
      end;
      E200 := E200 - 1;
      E202 := E202 - 1;
      declare
         procedure F5;
         pragma Import (Ada, F5, "aunit__simple_test_cases__finalize_spec");
      begin
         F5;
      end;
      declare
         procedure F6;
         pragma Import (Ada, F6, "aunit__test_filters__finalize_spec");
      begin
         F6;
      end;
      E153 := E153 - 1;
      declare
         procedure F7;
         pragma Import (Ada, F7, "aunit__assertions__finalize_spec");
      begin
         F7;
      end;
      E160 := E160 - 1;
      declare
         procedure F8;
         pragma Import (Ada, F8, "aunit__test_results__finalize_spec");
      begin
         F8;
      end;
      declare
         procedure F9;
         pragma Import (Ada, F9, "aunit__tests__finalize_spec");
      begin
         E185 := E185 - 1;
         F9;
      end;
      E191 := E191 - 1;
      declare
         procedure F10;
         pragma Import (Ada, F10, "system__pool_global__finalize_spec");
      begin
         F10;
      end;
      E135 := E135 - 1;
      declare
         procedure F11;
         pragma Import (Ada, F11, "ada__text_io__finalize_spec");
      begin
         F11;
      end;
      E239 := E239 - 1;
      declare
         procedure F12;
         pragma Import (Ada, F12, "ada__strings__unbounded__finalize_spec");
      begin
         F12;
      end;
      E245 := E245 - 1;
      declare
         procedure F13;
         pragma Import (Ada, F13, "system__storage_pools__subpools__finalize_spec");
      begin
         F13;
      end;
      E187 := E187 - 1;
      declare
         procedure F14;
         pragma Import (Ada, F14, "system__finalization_masters__finalize_spec");
      begin
         F14;
      end;
      declare
         procedure F15;
         pragma Import (Ada, F15, "system__file_io__finalize_body");
      begin
         E141 := E141 - 1;
         F15;
      end;
      declare
         procedure Reraise_Library_Exception_If_Any;
            pragma Import (Ada, Reraise_Library_Exception_If_Any, "__gnat_reraise_library_exception_if_any");
      begin
         Reraise_Library_Exception_If_Any;
      end;
   end finalize_library;

   procedure adafinal is
      procedure s_stalib_adafinal;
      pragma Import (Ada, s_stalib_adafinal, "system__standard_library__adafinal");

      procedure Runtime_Finalize;
      pragma Import (C, Runtime_Finalize, "__gnat_runtime_finalize");

   begin
      if not Is_Elaborated then
         return;
      end if;
      Is_Elaborated := False;
      Runtime_Finalize;
      s_stalib_adafinal;
   end adafinal;

   type No_Param_Proc is access procedure;
   pragma Favor_Top_Level (No_Param_Proc);

   procedure adainit is
      Main_Priority : Integer;
      pragma Import (C, Main_Priority, "__gl_main_priority");
      Time_Slice_Value : Integer;
      pragma Import (C, Time_Slice_Value, "__gl_time_slice_val");
      WC_Encoding : Character;
      pragma Import (C, WC_Encoding, "__gl_wc_encoding");
      Locking_Policy : Character;
      pragma Import (C, Locking_Policy, "__gl_locking_policy");
      Queuing_Policy : Character;
      pragma Import (C, Queuing_Policy, "__gl_queuing_policy");
      Task_Dispatching_Policy : Character;
      pragma Import (C, Task_Dispatching_Policy, "__gl_task_dispatching_policy");
      Priority_Specific_Dispatching : System.Address;
      pragma Import (C, Priority_Specific_Dispatching, "__gl_priority_specific_dispatching");
      Num_Specific_Dispatching : Integer;
      pragma Import (C, Num_Specific_Dispatching, "__gl_num_specific_dispatching");
      Main_CPU : Integer;
      pragma Import (C, Main_CPU, "__gl_main_cpu");
      Interrupt_States : System.Address;
      pragma Import (C, Interrupt_States, "__gl_interrupt_states");
      Num_Interrupt_States : Integer;
      pragma Import (C, Num_Interrupt_States, "__gl_num_interrupt_states");
      Unreserve_All_Interrupts : Integer;
      pragma Import (C, Unreserve_All_Interrupts, "__gl_unreserve_all_interrupts");
      Detect_Blocking : Integer;
      pragma Import (C, Detect_Blocking, "__gl_detect_blocking");
      Default_Stack_Size : Integer;
      pragma Import (C, Default_Stack_Size, "__gl_default_stack_size");
      Default_Secondary_Stack_Size : System.Parameters.Size_Type;
      pragma Import (C, Default_Secondary_Stack_Size, "__gnat_default_ss_size");
      Bind_Env_Addr : System.Address;
      pragma Import (C, Bind_Env_Addr, "__gl_bind_env_addr");

      procedure Runtime_Initialize (Install_Handler : Integer);
      pragma Import (C, Runtime_Initialize, "__gnat_runtime_initialize");

      Finalize_Library_Objects : No_Param_Proc;
      pragma Import (C, Finalize_Library_Objects, "__gnat_finalize_library_objects");
      Binder_Sec_Stacks_Count : Natural;
      pragma Import (Ada, Binder_Sec_Stacks_Count, "__gnat_binder_ss_count");
      Default_Sized_SS_Pool : System.Address;
      pragma Import (Ada, Default_Sized_SS_Pool, "__gnat_default_ss_pool");

   begin
      if Is_Elaborated then
         return;
      end if;
      Is_Elaborated := True;
      Main_Priority := -1;
      Time_Slice_Value := -1;
      WC_Encoding := 'b';
      Locking_Policy := ' ';
      Queuing_Policy := ' ';
      Task_Dispatching_Policy := ' ';
      Priority_Specific_Dispatching :=
        Local_Priority_Specific_Dispatching'Address;
      Num_Specific_Dispatching := 0;
      Main_CPU := -1;
      Interrupt_States := Local_Interrupt_States'Address;
      Num_Interrupt_States := 0;
      Unreserve_All_Interrupts := 0;
      Detect_Blocking := 0;
      Default_Stack_Size := -1;

      ada_main'Elab_Body;
      Default_Secondary_Stack_Size := System.Parameters.Runtime_Default_Sec_Stack_Size;
      Binder_Sec_Stacks_Count := 1;
      Default_Sized_SS_Pool := Sec_Default_Sized_Stacks'Address;

      Runtime_Initialize (1);

      Finalize_Library_Objects := finalize_library'access;

      Ada.Exceptions'Elab_Spec;
      System.Soft_Links'Elab_Spec;
      System.Exception_Table'Elab_Body;
      E024 := E024 + 1;
      Ada.Containers'Elab_Spec;
      E040 := E040 + 1;
      Ada.Io_Exceptions'Elab_Spec;
      E068 := E068 + 1;
      Ada.Numerics'Elab_Spec;
      E031 := E031 + 1;
      Ada.Strings'Elab_Spec;
      E055 := E055 + 1;
      Ada.Strings.Maps'Elab_Spec;
      E057 := E057 + 1;
      Ada.Strings.Maps.Constants'Elab_Spec;
      E060 := E060 + 1;
      Interfaces.C'Elab_Spec;
      E045 := E045 + 1;
      System.Exceptions'Elab_Spec;
      E025 := E025 + 1;
      System.Object_Reader'Elab_Spec;
      E084 := E084 + 1;
      System.Dwarf_Lines'Elab_Spec;
      E050 := E050 + 1;
      System.Os_Lib'Elab_Body;
      E073 := E073 + 1;
      System.Soft_Links.Initialize'Elab_Body;
      E017 := E017 + 1;
      E015 := E015 + 1;
      System.Traceback.Symbolic'Elab_Body;
      E039 := E039 + 1;
      E011 := E011 + 1;
      Ada.Assertions'Elab_Spec;
      E243 := E243 + 1;
      Ada.Strings.Utf_Encoding'Elab_Spec;
      E123 := E123 + 1;
      Ada.Tags'Elab_Spec;
      Ada.Tags'Elab_Body;
      E109 := E109 + 1;
      Ada.Strings.Text_Buffers'Elab_Spec;
      E121 := E121 + 1;
      Gnat'Elab_Spec;
      E194 := E194 + 1;
      Ada.Streams'Elab_Spec;
      E137 := E137 + 1;
      System.File_Control_Block'Elab_Spec;
      E145 := E145 + 1;
      System.Finalization_Root'Elab_Spec;
      E144 := E144 + 1;
      Ada.Finalization'Elab_Spec;
      E142 := E142 + 1;
      System.File_Io'Elab_Body;
      E141 := E141 + 1;
      System.Storage_Pools'Elab_Spec;
      E189 := E189 + 1;
      System.Finalization_Masters'Elab_Spec;
      System.Finalization_Masters'Elab_Body;
      E187 := E187 + 1;
      System.Storage_Pools.Subpools'Elab_Spec;
      E245 := E245 + 1;
      Ada.Strings.Unbounded'Elab_Spec;
      E239 := E239 + 1;
      Ada.Calendar'Elab_Spec;
      Ada.Calendar'Elab_Body;
      E164 := E164 + 1;
      Ada.Text_Io'Elab_Spec;
      Ada.Text_Io'Elab_Body;
      E135 := E135 + 1;
      System.Pool_Global'Elab_Spec;
      E191 := E191 + 1;
      E151 := E151 + 1;
      E149 := E149 + 1;
      E158 := E158 + 1;
      E155 := E155 + 1;
      Aunit.Tests'Elab_Spec;
      E185 := E185 + 1;
      Aunit.Time_Measure'Elab_Spec;
      E162 := E162 + 1;
      Aunit.Test_Results'Elab_Spec;
      E160 := E160 + 1;
      Aunit.Assertions'Elab_Spec;
      Aunit.Assertions'Elab_Body;
      E153 := E153 + 1;
      Aunit.Test_Filters'Elab_Spec;
      Aunit.Simple_Test_Cases'Elab_Spec;
      E202 := E202 + 1;
      E200 := E200 + 1;
      Aunit.Reporter'Elab_Spec;
      E197 := E197 + 1;
      Aunit.Reporter.Text'Elab_Spec;
      E214 := E214 + 1;
      Aunit.Test_Fixtures'Elab_Spec;
      E226 := E226 + 1;
      E224 := E224 + 1;
      Aunit.Test_Suites'Elab_Spec;
      E222 := E222 + 1;
      E220 := E220 + 1;
      Fixture_Reader'Elab_Spec;
      E228 := E228 + 1;
      E251 := E251 + 1;
      E255 := E255 + 1;
      E253 := E253 + 1;
   end adainit;

   procedure Ada_Main_Program;
   pragma Import (Ada, Ada_Main_Program, "_ada_test_main");

   function main
     (argc : Integer;
      argv : System.Address;
      envp : System.Address)
      return Integer
   is
      procedure Initialize (Addr : System.Address);
      pragma Import (C, Initialize, "__gnat_initialize");

      procedure Finalize;
      pragma Import (C, Finalize, "__gnat_finalize");
      SEH : aliased array (1 .. 2) of Integer;

      Ensure_Reference : aliased System.Address := Ada_Main_Program_Name'Address;
      pragma Volatile (Ensure_Reference);

   begin
      if gnat_argc = 0 then
         gnat_argc := argc;
         gnat_argv := argv;
      end if;
      gnat_envp := envp;

      Initialize (SEH'Address);
      adainit;
      Ada_Main_Program;
      adafinal;
      Finalize;
      return (gnat_exit_status);
   end;

--  BEGIN Object file/option list
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128251-4c5f44c88991440bb8f70e6fe578fc75/demand-565b9fd5da4646f39532c1439e944654-20261214-201744/work/ada/obj/tests/fixture_reader.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128251-4c5f44c88991440bb8f70e6fe578fc75/demand-565b9fd5da4646f39532c1439e944654-20261214-201744/work/ada/obj/tests/fixture_replay.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128251-4c5f44c88991440bb8f70e6fe578fc75/demand-565b9fd5da4646f39532c1439e944654-20261214-201744/work/ada/obj/tests/ricemath_dynamics_counts.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128251-4c5f44c88991440bb8f70e6fe578fc75/demand-565b9fd5da4646f39532c1439e944654-20261214-201744/work/ada/obj/tests/ricemath_dynamics.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128251-4c5f44c88991440bb8f70e6fe578fc75/demand-565b9fd5da4646f39532c1439e944654-20261214-201744/work/ada/obj/tests/test_main.o
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-128251-4c5f44c88991440bb8f70e6fe578fc75/demand-565b9fd5da4646f39532c1439e944654-20261214-201744/work/ada/obj/tests/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-128251-4c5f44c88991440bb8f70e6fe578fc75/demand-565b9fd5da4646f39532c1439e944654-20261214-201744/work/ada/obj/tests/
   --   -L/usr/lib/x86_64-linux-gnu/ada/adalib/aunit/
   --   -L/usr/lib/gcc/x86_64-linux-gnu/14/adalib/
   --   -shared
   --   -lgnat-14
   --   -ldl
--  END Object file/option list   

end ada_main;
